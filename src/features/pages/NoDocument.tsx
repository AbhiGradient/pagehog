import { pickPdfs } from '../../services/files';
import { useOpenStore } from '../../state/open/openStore';
import { Button, EmptyState } from '../../ui';

export function NoDocument({ purpose }: { purpose: string }) {
  const openPaths = useOpenStore((state) => state.openPaths);
  return (
    <EmptyState
      icon="file"
      title="Open a PDF to begin"
      description={`${purpose} Drop a PDF anywhere in this window or choose one.`}
      action={
        <Button
          variant="primary"
          icon="open"
          onClick={() => void pickPdfs(true).then((paths) => openPaths(paths))}
        >
          Open PDF
        </Button>
      }
    />
  );
}
