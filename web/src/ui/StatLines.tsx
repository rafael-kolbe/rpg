import { classNames } from '../utils/class-names.ts'

/** Lines in one column; more take two. */
const SHORT_LIST = 3

/**
 * What something does in numbers and rules, one fact per line, in green
 * under its description ("Counter +16%", "Stun 3 s"). Nothing when empty.
 */
export function StatLines({ lines, testId }: { lines: string[]; testId?: string }) {
  if (lines.length === 0) return null
  return (
    <ul
      className={classNames('stat-lines', lines.length > SHORT_LIST && 'stat-lines--wide')}
      data-testid={testId}
    >
      {lines.map((line) => (
        <li key={line}>{line}</li>
      ))}
    </ul>
  )
}
