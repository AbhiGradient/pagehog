import { useCallback, useRef, useState } from 'react';

export interface ReorderOptions {
  itemSelector: string;
  axis: 'x' | 'y';
  onMove: (index: number, insertBefore: number) => void;
}

export interface ReorderState {
  dragging: number | null;
  insertBefore: number | null;
}

const THRESHOLD = 6;

export function useReorder({ itemSelector, axis, onMove }: ReorderOptions) {
  const [state, setState] = useState<ReorderState>({ dragging: null, insertBefore: null });
  const origin = useRef<{ x: number; y: number; index: number; active: boolean } | null>(null);
  const container = useRef<HTMLElement | null>(null);

  const locate = useCallback(
    (clientX: number, clientY: number): number | null => {
      const root = container.current;
      if (!root) return null;
      const items = Array.from(root.querySelectorAll<HTMLElement>(itemSelector));
      if (items.length === 0) return null;
      let best = 0;
      let bestDistance = Number.POSITIVE_INFINITY;
      let before = true;
      items.forEach((item, index) => {
        const box = item.getBoundingClientRect();
        const centerX = box.left + box.width / 2;
        const centerY = box.top + box.height / 2;
        const distance = Math.hypot(clientX - centerX, clientY - centerY);
        if (distance < bestDistance) {
          bestDistance = distance;
          best = index;
          before = axis === 'x' ? clientX < centerX : clientY < centerY;
        }
      });
      return before ? best : best + 1;
    },
    [axis, itemSelector],
  );

  const begin = useCallback(
    (index: number, event: React.PointerEvent, root: HTMLElement | null) => {
      if (event.button !== 0) return;
      container.current = root;
      origin.current = { x: event.clientX, y: event.clientY, index, active: false };
      let pointer = { x: event.clientX, y: event.clientY };
      let frame = 0;
      const autoScroll = () => {
        const start = origin.current;
        const node = container.current;
        if (!start?.active || !node) return;
        const box = node.getBoundingClientRect();
        const edge = 48;
        if (pointer.y < box.top + edge)
          node.scrollTop -= Math.ceil((box.top + edge - pointer.y) / 4);
        else if (pointer.y > box.bottom - edge)
          node.scrollTop += Math.ceil((pointer.y - (box.bottom - edge)) / 4);
        setState({ dragging: start.index, insertBefore: locate(pointer.x, pointer.y) });
        frame = window.requestAnimationFrame(autoScroll);
      };
      const move = (moveEvent: PointerEvent) => {
        const start = origin.current;
        if (!start) return;
        pointer = { x: moveEvent.clientX, y: moveEvent.clientY };
        if (!start.active) {
          if (Math.hypot(moveEvent.clientX - start.x, moveEvent.clientY - start.y) < THRESHOLD)
            return;
          start.active = true;
          setState({ dragging: start.index, insertBefore: null });
          frame = window.requestAnimationFrame(autoScroll);
        }
        setState({
          dragging: start.index,
          insertBefore: locate(moveEvent.clientX, moveEvent.clientY),
        });
      };
      const finish = (upEvent: PointerEvent) => {
        window.removeEventListener('pointermove', move);
        window.removeEventListener('pointerup', finish);
        window.removeEventListener('pointercancel', finish);
        window.cancelAnimationFrame(frame);
        const start = origin.current;
        origin.current = null;
        setState({ dragging: null, insertBefore: null });
        if (start?.active && upEvent.type === 'pointerup') {
          const target = locate(upEvent.clientX, upEvent.clientY);
          if (target !== null) onMove(start.index, target);
        }
      };
      window.addEventListener('pointermove', move);
      window.addEventListener('pointerup', finish);
      window.addEventListener('pointercancel', finish);
    },
    [locate, onMove],
  );

  return { state, begin };
}
