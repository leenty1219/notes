---
title: "URL.AsyncBytes"
path: /documentation/foundation/url/asyncbytes
url: https://developer.apple.com/documentation/foundation/url/asyncbytes
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# URL.AsyncBytes

*Structure*

An asynchronous sequence of bytes loaded from the URL.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AsyncBytes
```

## Topics

### Creating an iterator

- [`makeAsyncIterator()`](asyncbytes/makeasynciterator().md) — Creates the asynchronous iterator that produces elements of this asynchronous sequence.
- [`URL.AsyncBytes.AsyncIterator`](asyncbytes/asynciterator.md) — The iterator type that produces elements of this asynchronous sequence.

### Adapting Textual Sequences

- [`lines`](lines.md) — The URL’s resource data, as an asynchronous sequence of lines of text.

### Supporting Types

- [`URL.AsyncBytes.Element`](asyncbytes/element.md) — The type of element produced by this asynchronous sequence.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Loading URL contents asynchronously

- [`resourceBytes`](resourcebytes.md) — The URL’s resource data, as an asynchronous sequence of bytes.
- [`lines`](lines.md) — The URL’s resource data, as an asynchronous sequence of lines of text.
