import { Component, type ReactNode } from 'react';
import { Button } from '@/components/ui/button';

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
      <div
        role="alert"
        className="rounded-xl border border-destructive/50 px-4 py-3 text-sm"
      >
        <p className="font-medium">This page stopped working.</p>
        <p className="mt-1 text-muted-foreground">{error.message}</p>
        <Button
          size="sm"
          variant="outline"
          className="mt-3"
          onClick={() => this.setState({ error: null })}
        >
          Try again
        </Button>
      </div>
    );
  }
}
