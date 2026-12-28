import { Component, type ReactNode } from 'react';
import { t } from '@/i18n';
import { Button } from './ui/button';
import { Message } from './ui/message';

/** Shows an error of a page instead of an empty window. */
export class ErrorBoundary extends Component<
  { children: ReactNode },
  { error: Error | null }
> {
  state = { error: null as Error | null };

  static getDerivedStateFromError(error: unknown) {
    return { error: error instanceof Error ? error : new Error(String(error)) };
  }

  render() {
    const { error } = this.state;
    if (!error) return this.props.children;
    return (
      <Message
        kind="error"
        title={t('This page stopped working')}
        className="m-6"
        action={
          <Button
            size="sm"
            variant="outline"
            onClick={() => this.setState({ error: null })}
          >
            {t('Try again')}
          </Button>
        }
      >
        {error.message}
      </Message>
    );
  }
}
