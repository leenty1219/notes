---
title: "FileWrapper.WritingOptions"
path: /documentation/foundation/filewrapper/writingoptions
url: https://developer.apple.com/documentation/foundation/filewrapper/writingoptions
kind: struct
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileWrapper.WritingOptions

*Structure*

Writing options that can be set by the [`write(to:options:originalContentsURL:)`](write(to_options_originalcontentsurl_)~417af5.md) method.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct WritingOptions
```

## Topics

### Constants

- [`atomic`](writingoptions/atomic.md) — Whether writing is done atomically.
- [`withNameUpdating`](writingoptions/withnameupdating.md) — Whether descendant file wrappers’[`filename`](filename.md) properties are set if the writing succeeds.

### Initializers

- [`init(rawValue:)`](writingoptions/init(rawvalue_)~856649.md)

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

- [`FileWrapper.ReadingOptions`](readingoptions.md) — Reading options that can be set by the [`init(url:options:)`](init(url_options_)-70161~97c989.md) and [`read(from:options:)`](read(from_options_)~2dff49.md) methods.
