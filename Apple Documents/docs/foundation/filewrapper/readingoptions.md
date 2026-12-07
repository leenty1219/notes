---
title: "FileWrapper.ReadingOptions"
path: /documentation/foundation/filewrapper/readingoptions
url: https://developer.apple.com/documentation/foundation/filewrapper/readingoptions
kind: struct
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileWrapper.ReadingOptions

*Structure*

Reading options that can be set by the [`init(url:options:)`](init(url_options_)-70161~97c989.md) and [`read(from:options:)`](read(from_options_)~2dff49.md) methods.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct ReadingOptions
```

## Overview

You can use the `NSFileWrapperReadingImmediate` and `NSFileWrapperReadingWithoutMapping` reading options together to take an exact snapshot of a file-system hierarchy that is safe from all errors (including the ones mentioned above) once reading has succeeded. If reading with both options succeeds, then subsequent invocations of the methods listed in the comment for the `NSFileWrapperReadingImmediate` reading option to the receiver and all its descendant file wrappers will never fail. However, note that reading with both options together is expensive in terms of both I/O and memory for large files, or directories containing large files, or even directories containing many small files.

## Topics

### Constants

- [`immediate`](readingoptions/immediate.md) — The option to read files immediately after creating a file wrapper.
- [`withoutMapping`](readingoptions/withoutmapping.md) — Whether file mapping for regular file wrappers is disallowed.

### Initializers

- [`init(rawValue:)`](readingoptions/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`FileWrapper.WritingOptions`](writingoptions.md) — Writing options that can be set by the [`write(to:options:originalContentsURL:)`](write(to_options_originalcontentsurl_)~417af5.md) method.
