<?php

declare(strict_types=1);

namespace Tests\Support;

use App\Clock\Clock;
use App\Http\LiveFeed;
use App\Recorder\LiveSnapshot;
use Closure;
use Fiber;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Testing\TestResponse;

/**
 * An open `text/event-stream` response, read event by event (port of Rust tests/common
 * `SseStream`).
 *
 * Rust reads the body frame by frame against a real-time deadline. Here the stream's body runs in
 * a Fiber, and the {@see LiveFeed} bound by {@see self::bindFeed()} suspends it at each poll, so
 * the test decides when the feed looks at the snapshot again: one resume is one poll. "Within
 * 2 s" becomes "within N polls".
 */
final class SseStream
{
    public string $buf = '';

    /** Keep-alive comments (`:` lines) read so far. */
    public int $comments = 0;

    private Fiber $fiber;

    public function __construct(public readonly TestResponse $response)
    {
        $this->fiber = new Fiber(fn () => $response->baseResponse->sendContent());
    }

    /**
     * Binds a LiveFeed whose sleep hands control back to the test; `$onSleep(ms)` runs first
     * (e.g. to advance the fake clock by the poll interval).
     */
    public static function bindFeed(Application $app, ?Closure $onSleep = null, int $pollMs = 250, int $maxMs = 600_000): void
    {
        $app->instance(LiveFeed::class, new LiveFeed(
            $app->make(LiveSnapshot::class),
            $app->make(Clock::class),
            sleep: function (int $ms) use ($onSleep): void {
                if ($onSleep !== null) {
                    $onSleep($ms);
                }
                Fiber::suspend();
            },
            pollMs: $pollMs,
            maxMs: $maxMs,
        ));
    }

    public function status(): int
    {
        return $this->response->getStatusCode();
    }

    public function contentType(): string
    {
        return (string) $this->response->headers->get('content-type');
    }

    /** True once the feed has returned (the server closed the stream). */
    public function ended(): bool
    {
        return $this->fiber->isTerminated();
    }

    /**
     * The next event that is not a keep-alive, or null if none comes within `$polls` polls or
     * the stream ends.
     *
     * @return array{event: string, data: mixed}|null
     */
    public function nextWithin(int $polls): ?array
    {
        for ($i = 0; ; $i++) {
            while (($end = strpos($this->buf, "\n\n")) !== false) {
                $raw = substr($this->buf, 0, $end + 2);
                $this->buf = substr($this->buf, $end + 2);
                $event = 'message';
                $data = '';
                foreach (explode("\n", rtrim($raw, "\n")) as $line) {
                    if (str_starts_with($line, 'event:')) {
                        $event = trim(substr($line, 6));
                    } elseif (str_starts_with($line, 'data:')) {
                        $data .= ltrim(substr($line, 5));
                    } elseif (str_starts_with($line, ':')) {
                        $this->comments++;
                    }
                }
                if ($data === '') {
                    continue; // keep-alive comment
                }

                return ['event' => $event, 'data' => json_decode($data, true, flags: JSON_THROW_ON_ERROR)];
            }
            if ($i >= $polls || $this->ended()) {
                return null;
            }
            $this->pump();
        }
    }

    /**
     * The next event that is not a keep-alive; fails after 100 polls.
     *
     * @return array{event: string, data: mixed}
     */
    public function next(): array
    {
        $e = $this->nextWithin(100);
        expect($e)->not->toBeNull('an event within 100 polls');

        return $e;
    }

    /** Runs the feed until it ends or `$polls` polls pass, collecting what it writes. */
    public function drain(int $polls): void
    {
        for ($i = 0; $i < $polls && ! $this->ended(); $i++) {
            $this->pump();
        }
    }

    /** Runs the feed up to its next poll, appending what it writes to the buffer. */
    private function pump(): void
    {
        ob_start(function (string $chunk): string {
            $this->buf .= $chunk;

            return '';
        });
        try {
            $this->fiber->isStarted() ? $this->fiber->resume() : $this->fiber->start();
        } finally {
            ob_end_flush();
        }
    }
}
