import type { Annotation } from '../../services/ipc/types';
import { arrowHead } from './geometry';

interface AnnotationShapeProps {
  annotation: Annotation;
  w: number;
  h: number;
}

export function AnnotationShape({ annotation, w, h }: AnnotationShapeProps) {
  const ink = annotation.color === 'black' ? '#000' : '#fff';
  const stroke = {
    stroke: ink,
    strokeWidth: annotation.width,
    strokeLinecap: 'round' as const,
    strokeLinejoin: 'round' as const,
    fill: 'none',
  };
  const { kind } = annotation;
  let body: React.ReactNode = null;
  switch (kind.type) {
    case 'ink':
      body = kind.strokes.map((points, index) => {
        const mapped = points.map((point) => [point[0] * w, point[1] * h] as const);
        const first = mapped[0]!;
        const path =
          mapped.length === 1
            ? `M${first[0]} ${first[1]}l0.01 0`
            : `M${mapped.map((point) => `${point[0]} ${point[1]}`).join('L')}`;
        return <path key={index} d={path} {...stroke} />;
      });
      break;
    case 'highlight':
      body = (
        <rect
          x={kind.rect[0] * w}
          y={kind.rect[1] * h}
          width={kind.rect[2] * w}
          height={kind.rect[3] * h}
          fill={ink}
          style={{ mixBlendMode: 'multiply' }}
        />
      );
      break;
    case 'rectangle':
      body = (
        <rect
          x={kind.rect[0] * w}
          y={kind.rect[1] * h}
          width={kind.rect[2] * w}
          height={kind.rect[3] * h}
          {...stroke}
        />
      );
      break;
    case 'ellipse':
      body = (
        <ellipse
          cx={(kind.rect[0] + kind.rect[2] / 2) * w}
          cy={(kind.rect[1] + kind.rect[3] / 2) * h}
          rx={(kind.rect[2] * w) / 2}
          ry={(kind.rect[3] * h) / 2}
          {...stroke}
        />
      );
      break;
    case 'line':
    case 'arrow': {
      const from: [number, number] = [kind.from[0] * w, kind.from[1] * h];
      const to: [number, number] = [kind.to[0] * w, kind.to[1] * h];
      const wings = kind.type === 'arrow' ? arrowHead(from, to, annotation.width) : [];
      body = (
        <>
          <line x1={from[0]} y1={from[1]} x2={to[0]} y2={to[1]} {...stroke} />
          {wings.map((wing, index) => (
            <line key={index} x1={to[0]} y1={to[1]} x2={wing[0]} y2={wing[1]} {...stroke} />
          ))}
        </>
      );
      break;
    }
    case 'text': {
      const x = kind.rect[0] * w + 2;
      const y = kind.rect[1] * h;
      body = kind.text.split('\n').map((line, index) => (
        <text
          key={index}
          x={x}
          y={y + kind.font_size * 0.95 + kind.font_size * 1.2 * index}
          fontSize={kind.font_size}
          fontFamily="Helvetica, Arial, sans-serif"
          fill={ink}
          xmlSpace="preserve"
        >
          {line}
        </text>
      ));
      break;
    }
  }
  return <g opacity={annotation.opacity}>{body}</g>;
}
