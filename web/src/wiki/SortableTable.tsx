import { useState, type ReactNode } from 'react'

/** A column of the table. */
interface Column<T> {
  key: string
  label: string
  render: (row: T) => ReactNode
  /** What the column sorts by; a column without it does not sort. */
  sortBy?: (row: T) => string | number
  /** Right-aligned (numbers). */
  numeric?: boolean
}

interface Props<T> {
  rows: T[]
  columns: Column<T>[]
  rowKey: (row: T) => string
  rowTestId?: (row: T) => string
  /** The text shown when there are no rows. */
  empty: string
}

/** A database table: a click on a header sorts by it, a second click reverses. */
export function SortableTable<T>({ rows, columns, rowKey, rowTestId, empty }: Props<T>) {
  const [sort, setSort] = useState<{ key: string; up: boolean } | null>(null)
  const column = columns.find((c) => c.key === sort?.key)
  const sorted =
    column?.sortBy === undefined
      ? rows
      : rows.toSorted((a, b) => {
          const [x, y] = [column.sortBy?.(a) ?? 0, column.sortBy?.(b) ?? 0]
          const order =
            typeof x === 'number' && typeof y === 'number'
              ? x - y
              : String(x).localeCompare(String(y))
          return sort?.up === false ? -order : order
        })
  const toggle = (key: string) =>
    setSort((current) => ({ key, up: current?.key === key ? !current.up : true }))

  return (
    <div className="wk-scroll">
      <table className="wk-table">
        <thead>
          <tr>
            {columns.map((c) => (
              <th key={c.key} className={c.numeric ? 'wk-num' : undefined}>
                {c.sortBy === undefined ? (
                  c.label
                ) : (
                  <button type="button" className="wk-sort" onClick={() => toggle(c.key)}>
                    {c.label}
                    {sort?.key === c.key && (sort.up ? ' ▲' : ' ▼')}
                  </button>
                )}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {sorted.length === 0 && (
            <tr>
              <td colSpan={columns.length} className="wk-empty">
                {empty}
              </td>
            </tr>
          )}
          {sorted.map((row) => (
            <tr key={rowKey(row)} data-testid={rowTestId?.(row)}>
              {columns.map((c) => (
                <td key={c.key} className={c.numeric ? 'wk-num' : undefined}>
                  {c.render(row)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}
