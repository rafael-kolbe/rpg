import { useTranslation } from '../i18n/use-translation.ts'
import { classNames } from '../utils/class-names.ts'
import { initialsOf } from '../utils/initials.ts'
import { portraitOf } from './portraits.ts'
import './avatars.css'

/**
 * Whoever `nameId` names, in a disc: the drawing when there is one, else the
 * initials of the name. The disc's color comes from `--portrait-disc`; the
 * size from the parent.
 */
export function Portrait({ nameId, className }: { nameId: string; className?: string }) {
  const { t } = useTranslation()
  const art = portraitOf(nameId)
  return (
    <span className={classNames('portrait', className)} aria-hidden="true">
      {art === undefined ? (
        <span className="portrait__initials">{initialsOf(t(nameId))}</span>
      ) : (
        <img className="portrait__art" src={art} alt="" draggable={false} />
      )}
    </span>
  )
}
