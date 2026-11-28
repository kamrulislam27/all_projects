import type { ElementType, ReactNode } from 'react';

export interface PageComponentProps {
  children: ReactNode;
}

export type PageComponent = ElementType<PageComponentProps>;
