import { useEffect, useState } from 'react';

import { ipc, toIpcError } from '../../services/ipc/client';
import type { AppInfo } from '../../services/ipc/types';

export function useAppInfo(): { info: AppInfo | null; failure: string | null } {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  useEffect(() => {
    ipc
      .appInfo()
      .then(setInfo)
      .catch((error: unknown) => setFailure(toIpcError(error).message));
  }, []);
  return { info, failure };
}
