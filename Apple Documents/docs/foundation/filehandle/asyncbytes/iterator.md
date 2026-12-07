---
title: "FileHandle.AsyncBytes.Iterator"
path: /documentation/foundation/filehandle/asyncbytes/iterator
url: https://developer.apple.com/documentation/foundation/filehandle/asyncbytes/iterator
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# FileHandle.AsyncBytes.Iterator

*Structure*

An iterator that produces the bytes of a file handle.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen struct Iterator
```

## Relationships

### Conforms To

- [`AsyncIteratorProtocol`](../../../swift/asynciteratorprotocol.md) — A type that asynchronously supplies the values of a sequence one at a time.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
