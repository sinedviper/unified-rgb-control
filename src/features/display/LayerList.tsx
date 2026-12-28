import { cn } from 'cn';
import {
  ChevronDown,
  ChevronUp,
  Gauge,
  Image,
  Trash2,
  Type,
} from 'lucide-react';
import { t } from '@/i18n';
import { Button } from '@/components/ui/button';
import type { Layer } from '@/services/backend';
import { layerName, MAX_LAYERS } from './layers';

/** Front to back. The background is always last. */
export function LayerList({
  layers,
  selected,
  onSelect,
  onSwap,
  onDelete,
}: {
  /** Back to front, as they are drawn. */
  layers: Layer[];
  /** Null for the background. */
  selected: number | null;
  onSelect: (id: number | null) => void;
  onSwap: (index: number, other: number) => void;
  onDelete: (id: number) => void;
}) {
  const last = layers.length - 1;
  return (
    <ol
      aria-label={t('Layers, front to back')}
      className="flex flex-col gap-0.5"
    >
      {layers
        .map((layer, index) => {
          const name = layerName(layer);
          const Icon = layer.content.type === 'text' ? Type : Gauge;
          const isSelected = layer.id === selected;
          return (
            <li key={layer.id} className={cn('lrow', isSelected && 'on')}>
              <button
                type="button"
                className="layer"
                aria-pressed={isSelected}
                title={name}
                onClick={() => onSelect(layer.id)}
              >
                <Icon className="ic" aria-hidden />
                <span className="truncate">{name}</span>
              </button>
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={t('Bring {name} forward', { name })}
                title={t('Bring forward')}
                disabled={index === last}
                onClick={() => onSwap(index, index + 1)}
              >
                <ChevronUp />
              </Button>
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={t('Send {name} backward', { name })}
                title={t('Send backward')}
                disabled={index === 0}
                onClick={() => onSwap(index, index - 1)}
              >
                <ChevronDown />
              </Button>
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={t('Delete {name}', { name })}
                title={t('Delete')}
                onClick={() => onDelete(layer.id)}
              >
                <Trash2 />
              </Button>
            </li>
          );
        })
        .reverse()}
      <li className={cn('lrow', selected === null && 'on')}>
        <button
          type="button"
          className="layer"
          aria-pressed={selected === null}
          onClick={() => onSelect(null)}
        >
          <Image className="ic" aria-hidden />
          {t('Background')}
        </button>
      </li>
      <li className="cap muted mt-2">
        {t('{count} of {max} layers. Top of the list is in front.', {
          count: layers.length,
          max: MAX_LAYERS,
        })}
      </li>
    </ol>
  );
}
