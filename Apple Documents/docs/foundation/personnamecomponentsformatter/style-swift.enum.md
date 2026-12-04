---
title: "PersonNameComponentsFormatter.Style"
path: /documentation/foundation/personnamecomponentsformatter/style-swift.enum
url: https://developer.apple.com/documentation/foundation/personnamecomponentsformatter/style-swift.enum
kind: enum
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# PersonNameComponentsFormatter.Style

*Enumeration*

The formatting styles for person name components.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Style
```

## Topics

### Constants

- [`PersonNameComponentsFormatter.Style.default`](style-swift.enum/default.md)
- [`PersonNameComponentsFormatter.Style.short`](style-swift.enum/short.md)
- [`PersonNameComponentsFormatter.Style.medium`](style-swift.enum/medium.md)
- [`PersonNameComponentsFormatter.Style.long`](style-swift.enum/long.md)
- [`PersonNameComponentsFormatter.Style.abbreviated`](style-swift.enum/abbreviated.md)

### Initializers

- [`init(rawValue:)`](style-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`PersonNameComponentsFormatter.Options`](options.md) — Options for formatting person name components.
- [Attributed String Key](../attributed-string-key.md) — This constant is used as a key for person name component attributes in attributed strings returned by the [`annotatedString(from:)`](annotatedstring(from_)~3de8a4.md) method
- [Attributed String Components](../attributed-string-components.md) — These constants are used to identify individual components of attributed strings returned by the [`annotatedString(from:)`](annotatedstring(from_)~3de8a4.md) method.
- [Component Delimiter](../component-delimiter.md) — This constant defines the delimiter used to separate name components.
