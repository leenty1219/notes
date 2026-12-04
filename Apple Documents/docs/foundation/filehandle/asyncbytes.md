---
title: "FileHandle.AsyncBytes"
path: /documentation/foundation/filehandle/asyncbytes
url: https://developer.apple.com/documentation/foundation/filehandle/asyncbytes
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# FileHandle.AsyncBytes

*Structure*

An asynchronous sequence of bytes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AsyncBytes
```

## Overview

Use the `for`-`await`-`in` syntax to iterate over the bytes in this sequence. For text files, you can also use its [`characters`](../../swift/asyncsequence/characters.md), [`unicodeScalars`](../../swift/asyncsequence/unicodescalars.md), or [`lines`](../../swift/asyncsequence/lines.md) properties to retrieve the contents in a more convenient format. Since all of these properties conform to [`AsyncSequence`](../../swift/asyncsequence.md), as does the [`FileHandle`](../filehandle.md) property [`bytes`](bytes.md), you can use methods defined by [`AsyncSequence`](../../swift/asyncsequence.md) to perform powerful inline processing. For example, you can skip the first `n` bytes of the file with `myFileHandle.bytes.prefix(n)`.

## Topics

### Adapting Textual Sequences

- [`AsyncCharacterSequence`](../asynccharactersequence.md) — An asynchronous sequence of characters.
- [`AsyncUnicodeScalarSequence`](../asyncunicodescalarsequence.md) — An asychronous sequence of Unicode scalar values.
- [`AsyncLineSequence`](../asynclinesequence.md) — An asynchronous sequence of lines of text.

### Creating an Iterator

- [`makeAsyncIterator()`](asyncbytes/makeasynciterator().md) — Creates the asynchronous iterator that produces elements of this asynchronous sequence.

### Structures

- [`FileHandle.AsyncBytes.Iterator`](asyncbytes/iterator.md) — An iterator that produces the bytes of a file handle.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Reading from a file handle asynchronously

- [`bytes`](bytes.md) — The file’s contents, as an asynchronous sequence of bytes.
