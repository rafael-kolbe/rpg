import type { ReactNode } from 'react'

interface Props {
  /** Label and value, laid out `perRow` pairs to a row. */
  fields: [string, ReactNode][]
  /** A picture cell on the left, beside every row. */
  face?: ReactNode
  perRow?: number
  testId?: string
}

/**
 * The data block of an entry page: label and value pairs in a grid. A last
 * row left short gets blank cells, so the block closes square without
 * stretching a value over the columns.
 */
export function InfoTable({ fields, face, perRow = 3, testId }: Props) {
  // Values share the width evenly (labels take only what they need), so a
  // long value does not push its neighbor's column narrow.
  const width = `${Math.floor(100 / perRow)}%`
  const rows: [string, ReactNode][][] = []
  for (let i = 0; i < fields.length; i += perRow) rows.push(fields.slice(i, i + perRow))
  return (
    <div className="wk-scroll">
      <table className="wk-info" data-testid={testId}>
        <tbody>
          {rows.map((row, index) => (
            <tr key={row[0]?.[0] ?? index}>
              {index === 0 && face !== undefined && (
                <td className="wk-face" rowSpan={rows.length}>
                  {face}
                </td>
              )}
              {row.map(([label, value]) => (
                <Pair key={label} label={label} value={value} width={width} />
              ))}
              {Array.from({ length: perRow - row.length }, (_, blank) => (
                <Blank key={`blank-${blank}`} width={width} />
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}

function Pair({ label, value, width }: { label: string; value: ReactNode; width: string }) {
  return (
    <>
      <th>{label}</th>
      <td style={{ width }}>{value}</td>
    </>
  )
}

/** An empty label and value, to fill a short last row. */
function Blank({ width }: { width: string }) {
  return (
    <>
      <th className="wk-info__blank" />
      <td className="wk-info__blank" style={{ width }} />
    </>
  )
}
