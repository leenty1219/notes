---
title: "PersonNameComponentsFormatter.Options"
path: /documentation/foundation/personnamecomponentsformatter/options
url: https://developer.apple.com/documentation/foundation/personnamecomponentsformatter/options
kind: struct
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# PersonNameComponentsFormatter.Options

*Structure*

Options for formatting person name components.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Options
```

## Topics

### Constants

- [`phonetic`](options/phonetic.md) — The formatter should format the component object’s `phoneticRepresentation` components instead of its own components.

### Initializers

- [`init(rawValue:)`](options/init(rawvalue_)~856649.md)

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

- [`PersonNameComponentsFormatter.Style`](style-swift.enum.md) — The formatting styles for person name components.
- [Attributed String Key](../attributed-string-key.md) — This constant is used as a key for person name component attributes in attributed strings returned by the [`annotatedString(from:)`](annotatedstring(from_)~3de8a4.md) method
- [Attributed String Components](../attributed-string-components.md) — These constants are used to identify individual components of attributed strings returned by the [`annotatedString(from:)`](annotatedstring(from_)~3de8a4.md) method.
- [Component Delimiter](../component-delimiter.md) — This constant defines the delimiter used to separate name components.
