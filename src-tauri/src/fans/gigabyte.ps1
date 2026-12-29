# Passes commands of the fan helper on to the service of Gigabyte Control Center,
# which only answers .NET programs of administrators. One line of JSON each way.
# It uses the installed libraries of Gigabyte, and ends with its input.
param([string]$Folder, [string]$Port = 'GigabyteEngine')

$ErrorActionPreference = 'Stop'
$utf8 = New-Object Text.UTF8Encoding $false
$in = New-Object IO.StreamReader ([Console]::OpenStandardInput()), $utf8
$out = New-Object IO.StreamWriter ([Console]::OpenStandardOutput()), $utf8
$out.AutoFlush = $true

function Open-Service {
    Add-Type -AssemblyName System.Runtime.Remoting
    foreach ($name in 'Gigabyte.dll', 'Gigabyte.ComputerSystemHardware.dll', 'Gigabyte.EnvironmentControl.Common.dll') {
        $file = Join-Path $Folder $name
        if (Test-Path -LiteralPath $file) { $library = [Reflection.Assembly]::LoadFrom($file) }
    }
    $channel = New-Object Runtime.Remoting.Channels.Ipc.IpcClientChannel
    [Runtime.Remoting.Channels.ChannelServices]::RegisterChannel($channel, $false)
    $space = 'Gigabyte.EnvironmentControl.Common'
    $script:fanSpace = "$space.CoolingDevice.Fan"
    $script:library = $library
    $script:kinds = $library.GetType("$space.HardwareMonitor.SensorTypes", $true)
    $script:type = $library.GetType("$fanSpace.ISmartGuardianFanControlCoordinateSystem", $true)
    $url = "ipc://$Port/EnvironmentControl/SmartGuardianFanControlCoordinateSystem"
    $script:service = [Activator]::GetObject($type, $url)
}

# PowerShell cannot call remote objects by itself.
function Invoke-Service([string]$Method, [object[]]$Values) {
    $plain = New-Object object[] $Values.Count
    for ($i = 0; $i -lt $Values.Count; $i++) {
        if ($null -ne $Values[$i]) { $plain[$i] = $Values[$i].PSObject.BaseObject }
    }
    try { $result = $type.GetMethod($Method).Invoke($service, $plain) }
    catch { throw $_.Exception.GetBaseException() }
    # Values the service has filled in are in the same list.
    [pscustomobject]@{ Result = $result; Values = $plain }
}

function Get-Titles([string]$Kind, [int]$Count) {
    for ($i = 0; $i -lt $Count; $i++) {
        (Invoke-Service 'GetSensorTitle' @([Enum]::Parse($kinds, $Kind), $i, $null)).Values[2]
    }
}

function Get-Info {
    $isSupported = (Invoke-Service 'get_IsSupported' @()).Result
    if (-not $isSupported) { return @{ fans = @(); temperatures = @() } }
    $info = (Invoke-Service 'get_HardwareInfo' @()).Result
    @{
        fans         = @(Get-Titles 'Fan' $info.FanControlCount)
        temperatures = @(Get-Titles 'Temperature' $info.TemperatureInputCount)
    }
}

function Get-Sensors {
    $lists = (New-Object 'Collections.Generic.List[float]'), (New-Object 'Collections.Generic.List[float]')
    $answer = Invoke-Service 'GetHardwareMonitorDatas' $lists
    @{ temperatures = @($answer.Values[0].ToArray()); speeds = @($answer.Values[1].ToArray()) }
}

function Get-Fan([int]$Fan) {
    $empty = $library.CreateInstance("$fanSpace.CoordinateSystem.SmartFanDataPointSet")
    if ($null -eq $empty) { throw 'Unknown library' }
    $set = (Invoke-Service 'Get' @($Fan, $empty)).Values[1]
    $points = foreach ($point in $set.DataPoints) { , @([int]$point.X, [int]$point.Y) }
    @{
        mode   = "$($set.Mode)"
        delta  = [int]$set.DeltaTemperature
        speed  = [int]$set.FanSpeed
        source = (Invoke-Service 'GetTemperatureInputSelection' @($Fan, 0)).Values[1]
        points = @($points)
    }
}

function Set-Fan([int]$Fan, $State) {
    $set = $library.CreateInstance("$fanSpace.CoordinateSystem.SmartFanDataPointSet")
    $set.Mode = $State.mode
    $set.DeltaTemperature = $State.delta
    $set.FanSpeed = $State.speed
    $point = $library.GetType("$fanSpace.CoordinateSystem.SmartFanDataPoint", $true)
    foreach ($values in $State.points) {
        $set.DataPoints.Add([Activator]::CreateInstance($point, [object[]]@([double]$values[0], [double]$values[1])))
    }
    $source = (Invoke-Service 'GetTemperatureInputSelection' @($Fan, 0)).Values[1]
    if ($source -ne $State.source) {
        $changed = (Invoke-Service 'SetTemperatureInputSelection' @($Fan, [int]$State.source)).Result
        if (-not $changed) { throw 'The temperature source was refused' }
    }
    [void](Invoke-Service 'Set' @($Fan, $set))
}

while ($null -ne ($line = $in.ReadLine())) {
    try {
        $request = $line | ConvertFrom-Json
        if ($null -eq $type) { Open-Service }
        $value = switch ($request.type) {
            'info' { Get-Info }
            'sensors' { Get-Sensors }
            'get' { Get-Fan $request.fan }
            'set' { Set-Fan $request.fan $request.state }
            default { throw 'Unknown command' }
        }
        $answer = @{ value = $value }
    }
    catch { $answer = @{ error = $_.Exception.Message } }
    $out.WriteLine((ConvertTo-Json $answer -Compress -Depth 6))
}
