import { Power, RefreshCw } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { ColorButton } from '@/components/ui/color-button';
import { Message } from '@/components/ui/message';
import { Slider } from '@/components/ui/slider';
import { useDelayed } from '@/features/windows/useDelayed';
import type { Rgb } from '@/services/backend';
import { useDeviceStore } from '@/stores/deviceStore';
import { EffectPicker } from './EffectPicker';
import { Palette } from './Palette';
import { lookOf, type LightOption } from './targets';

/**
 * Changes the light of one option. Needs a `key` per option, because it keeps
 * what the user chose while the devices are still changing.
 */
export function LightSettings({ option }: { option: LightOption }) {
  const { targets } = option;
  const { apply, failed, retry } = useDeviceStore();
  const look = lookOf(option);
  const [color, setColor] = useState(look.color);
  const [brightness, setBrightness] = useState(look.brightness);
  const [speed, setSpeed] = useState(look.speed);
  const [wanted, setWanted] = useState(look.effect);
  const [isOff, setIsOff] = useState(look.isOff);

  // Only what every target can show.
  const infos = targets
    .flatMap((target) => target.effects)
    .filter(({ effect }) =>
      targets.every((target) =>
        target.effects.some((info) => info.effect === effect),
      ),
    );
  // The same effect can have fewer settings on some devices.
  const chosen = infos.filter((info) => info.effect === wanted);
  const isEffect = chosen.length > 0;
  const effect = isEffect || wanted === null ? wanted : undefined;
  const hasColor = !isEffect || chosen.some((info) => info.hasColor);
  const hasBrightness = !isEffect || chosen.some((info) => info.hasBrightness);
  const hasSpeed = chosen.some((info) => info.hasSpeed);
  const drawn = targets.filter((target) =>
    target.effects.some((info) => info.effect === effect && info.drawnByApp),
  );

  const [applyLater, applyNow] = useDelayed(show);

  function show(
    nextEffect: string | null,
    nextColor: Rgb,
    nextBrightness: number,
    nextSpeed: number,
  ) {
    const base = { color: nextColor, brightness: nextBrightness };
    void apply(
      targets,
      nextEffect === null
        ? { type: 'static', ...base }
        : { type: 'effect', effect: nextEffect, ...base, speed: nextSpeed },
    );
  }

  function changeEffect(next: string | null) {
    applyNow();
    setWanted(next);
    setIsOff(false);
    show(next, color, brightness, speed);
  }

  function change(next: { color?: Rgb; brightness?: number; speed?: number }) {
    const nextColor = next.color ?? color;
    const nextBrightness = next.brightness ?? brightness;
    const nextSpeed = next.speed ?? speed;
    const nextEffect = effect ?? null;
    setColor(nextColor);
    setBrightness(nextBrightness);
    setSpeed(nextSpeed);
    setWanted(nextEffect);
    // Every change restarts an effect, and some devices store it.
    const run = isEffect ? applyLater : show;
    run(nextEffect, nextColor, nextBrightness, nextSpeed);
  }

  function turnOff() {
    applyNow();
    setIsOff(true);
    void apply(targets, { type: 'off' });
  }

  return (
    <div className="scroll flex flex-col gap-5">
      {failed && (
        <Message
          kind="error"
          title={`${failed.names.join(', ')} did not take the change`}
          action={
            <Button variant="outline" size="sm" onClick={() => void retry()}>
              <RefreshCw />
              Try again
            </Button>
          }
        >
          {failed.messages.map((text) => (
            <p key={text}>{text}</p>
          ))}
        </Message>
      )}

      <div className="flex items-center gap-3">
        <h1 className="h2 min-w-0 flex-1 truncate">
          {option.kind === 'zone' ? targets[0].name : option.label}
        </h1>
        <Button
          variant="outline"
          size="sm"
          onClick={() => (isOff ? changeEffect(effect ?? null) : turnOff())}
        >
          <Power />
          {isOff ? 'Turn on' : 'Turn off'}
        </Button>
      </div>

      <EffectPicker
        infos={infos}
        value={isOff ? undefined : effect}
        color={color}
        speed={speed}
        onChange={changeEffect}
      />

      {targets.length > 1 && (
        <p className="small muted">
          These work on all of your devices. Choose one device to see everything
          it can do.
        </p>
      )}
      {!isOff && drawn.length > 0 && (
        <Message kind="info" title="This effect needs the app">
          {drawn.map(({ name }) => name).join(', ')} cannot show it alone. The
          app draws it in small steps, and it stops when you quit from the tray.
        </Message>
      )}

      {!isOff && (
        <div className="grid grid-cols-2 gap-x-8 gap-y-4.5">
          {hasColor ? (
            <div className="col-span-2">
              <h2 className="lab mb-2.5">Color</h2>
              <div className="flex flex-wrap items-center gap-4">
                <ColorButton
                  className="w-37"
                  value={color}
                  onChange={(next) => change({ color: next })}
                />
                <Palette
                  current={color}
                  onPick={(next) => change({ color: next })}
                />
              </div>
            </div>
          ) : (
            <p className="muted col-span-2">
              {chosen[0].name} chooses its own colors.
            </p>
          )}
          {hasBrightness && (
            <Slider
              label="Brightness"
              value={brightness}
              onChange={(next) => change({ brightness: next })}
            />
          )}
          {hasSpeed && (
            <Slider
              label="Speed"
              value={speed}
              onChange={(next) => change({ speed: next })}
            />
          )}
        </div>
      )}
    </div>
  );
}
