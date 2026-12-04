---
title: "CardSession.EventStream"
path: /documentation/corenfc/cardsession/eventstream-swift.class
url: https://developer.apple.com/documentation/corenfc/cardsession/eventstream-swift.class
kind: class
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# CardSession.EventStream

*Class*

An asynchronous sequence of events produced by a card session.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
final class EventStream
```

## Overview

Get an asychronous sequence of this type from the card session’s [`eventStream`](eventstream-swift.property.md) property. Then use the Swift `for-await-in` syntax to receive and process events as the session produces them.

## Topics

### Creating an iterator

- [`CardSession.EventStream.Iterator`](eventstream-swift.class/iterator.md) — The iterator that produces elements of this asynchronous sequence.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Handling card events

- [`eventStream`](eventstream-swift.property.md) — An asynchronous sequence of events from the card session.
- [`CardSession.Event`](event.md) — A type that enumerates events produced by a card session.
