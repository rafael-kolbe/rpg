import type { I18nContextValue } from '../i18n/i18n-context.ts'
import type { Preview } from '../protocol/generated/Preview.ts'

/** The numbers shown over a target while the player aims at it. */
export function previewText(t: I18nContextValue['t'], preview: Preview): string {
  switch (preview.type) {
    case 'damage': {
      const range =
        preview.min === preview.max
          ? t('ui-preview-damage-exact', { amount: preview.min })
          : t('ui-preview-damage', { min: preview.min, max: preview.max })
      return preview.hitPercent === null
        ? range
        : t('ui-preview-hit', { range, percent: preview.hitPercent })
    }
    case 'heal':
      return t('ui-preview-heal', { amount: preview.amount })
    case 'restore_mp':
      return t('ui-preview-mp', { amount: preview.amount })
    case 'revive':
      return t('ui-preview-revive', { hp: preview.hp })
    case 'status':
      return t('ui-preview-status', {
        status: t(`ui-status-${preview.status}`),
        percent: preview.percent,
      })
  }
}
