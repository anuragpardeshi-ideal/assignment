export type Notice = { kind: 'success' | 'error' | 'info'; message: string }
export function Feedback({ notice }: { notice: Notice | null }) {
  return notice ? (
    <div className={`notice ${notice.kind}`} role={notice.kind === 'error' ? 'alert' : 'status'}>
      {notice.message}
    </div>
  ) : null
}
