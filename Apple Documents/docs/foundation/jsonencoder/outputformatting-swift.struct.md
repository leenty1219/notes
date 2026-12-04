---
title: "JSONEncoder.OutputFormatting"
path: /documentation/foundation/jsonencoder/outputformatting-swift.struct
url: https://developer.apple.com/documentation/foundation/jsonencoder/outputformatting-swift.struct
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONEncoder.OutputFormatting

*Structure*

The output formatting options that determine the readability, size, and element order of an encoded JSON object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct OutputFormatting
```

## Topics

### Formatting Output

- [`prettyPrinted`](outputformatting-swift.struct/prettyprinted.md) — The output formatting option that uses ample white space and indentation to make output easy to read.
- [`sortedKeys`](outputformatting-swift.struct/sortedkeys.md) — The output formatting option that sorts keys in lexicographic order.
- [`withoutEscapingSlashes`](outputformatting-swift.struct/withoutescapingslashes.md) — The output formatting option specifies that the output doesn’t prefix slash characters with escape characters.

### Creating Options

- [`init(rawValue:)`](outputformatting-swift.struct/init(rawvalue_)~856649.md) — Creates an OutputFormatting value with the given raw value.
- [`rawValue`](outputformatting-swift.struct/rawvalue.md) — The format’s default value.
- [`init()`](init().md) — Creates a new, reusable JSON encoder with the default formatting settings and encoding strategies.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Customizing Encoding

- [`outputFormatting`](outputformatting-swift.property.md) — A value that determines the readability, size, and element order of the encoded JSON object.
- [`keyEncodingStrategy`](keyencodingstrategy-swift.property.md) — A value that determines how to encode a  type’s coding keys as JSON keys.
- [`JSONEncoder.KeyEncodingStrategy`](keyencodingstrategy-swift.enum.md) — The values that determine how to encode a type’s coding keys as JSON keys.
- [`userInfo`](userinfo.md) — A dictionary you use to customize the encoding process by providing contextual information.
