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
 * row left short stretches its last value over the empty cells, so the
 * block always closes square.
 */
export function InfoTable({ fields, face, perRow = 3, testId }: Props) {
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
              {row.map(([label, value], column) => (
                <Pair
                  key={label}
                  label={label}
                  value={value}
                  span={column === row.length - 1 ? 1 + 2 * (perRow - row.length) : 1}
                />
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}

function Pair({ label, value, span }: { label: string; value: ReactNode; span: number }) {
  return (
    <>
      <th>{label}</th>
      <td colSpan={span}>{value}</td>
    </>
  )
}
