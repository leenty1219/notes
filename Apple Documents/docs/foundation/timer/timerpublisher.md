---
title: "Timer.TimerPublisher"
path: /documentation/foundation/timer/timerpublisher
url: https://developer.apple.com/documentation/foundation/timer/timerpublisher
kind: class
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Timer.TimerPublisher

*Class*

A publisher that repeatedly emits the current date on a given interval.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final class TimerPublisher
```

## Topics

### Initializers

- [`init(interval:tolerance:runLoop:mode:options:)`](timerpublisher/init(interval_tolerance_runloop_mode_options_)~6398e3.md) — Creates a publisher that repeatedly emits the current date on the given interval.

### Instance Properties

- [`interval`](timerpublisher/interval.md)
- [`mode`](timerpublisher/mode.md)
- [`options`](timerpublisher/options.md)
- [`runLoop`](timerpublisher/runloop.md)
- [`tolerance`](timerpublisher/tolerance.md)

## Relationships

### Conforms To

- [`ConnectablePublisher`](../../combine/connectablepublisher.md) — A publisher that provides an explicit means of connecting and canceling publication.
- [`Publisher`](../../combine/publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Firing Messages as a Combine Publisher

- [`publish(every:tolerance:on:in:options:)`](publish(every_tolerance_on_in_options_)~e5f62c.md) — Returns a publisher that repeatedly emits the current date on the given interval.
