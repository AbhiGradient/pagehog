import { type FormEvent, useEffect, useState } from 'react';

import { useOpenStore } from '../../state/open/openStore';
import { baseName } from '../../utils/path';
import { Button, Dialog } from '../../ui';

export function OpenPrompt() {
  const prompt = useOpenStore((state) => state.prompt);
  const error = useOpenStore((state) => state.error);
  const submit = useOpenStore((state) => state.submitPassword);
  const cancel = useOpenStore((state) => state.cancelPrompt);
  const dismiss = useOpenStore((state) => state.dismissError);
  const [password, setPassword] = useState('');

  useEffect(() => {
    setPassword('');
  }, [prompt?.path, prompt?.retry]);

  const onSubmit = (event: FormEvent) => {
    event.preventDefault();
    if (password) void submit(password);
  };

  return (
    <>
      <Dialog
        open={prompt !== null && error === null}
        title="Password required"
        onClose={() => void cancel()}
        actions={
          <>
            <Button variant="ghost" onClick={() => void cancel()}>
              Cancel
            </Button>
            <Button variant="primary" disabled={!password} onClick={() => void submit(password)}>
              Unlock
            </Button>
          </>
        }
      >
        <form onSubmit={onSubmit} className="form-stack">
          <p>
            {prompt ? baseName(prompt.path) : ''} is protected.
            {prompt?.retry ? ' That password was not correct.' : ''}
          </p>
          <input
            className="field"
            type="password"
            autoComplete="off"
            aria-label="Password"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
          />
        </form>
      </Dialog>
      <Dialog
        open={error !== null}
        title="Could not open the file"
        onClose={dismiss}
        actions={
          <Button variant="primary" onClick={dismiss}>
            OK
          </Button>
        }
      >
        <p>{error}</p>
      </Dialog>
    </>
  );
}
