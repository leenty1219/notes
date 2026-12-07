---
title: "JSONSerialization.WritingOptions"
path: /documentation/foundation/jsonserialization/writingoptions
url: https://developer.apple.com/documentation/foundation/jsonserialization/writingoptions
kind: struct
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONSerialization.WritingOptions

*Structure*

Options for writing JSON data.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct WritingOptions
```

## Topics

### Creating a Writing Options Instance

- [`init(rawValue:)`](writingoptions/init(rawvalue_)~856649.md) — Creates a set of JSON formatting options from an integer that represents those options.

### Formatting JSON

- [`fragmentsAllowed`](writingoptions/fragmentsallowed.md) — Specifies that the parser should allow top-level objects that aren’t arrays or dictionaries.
- [`prettyPrinted`](writingoptions/prettyprinted.md) — Specifies that the output uses white space and indentation to make the resulting data more readable.
- [`sortedKeys`](writingoptions/sortedkeys.md) — Specifies that the output sorts keys in lexicographic order.
- [`withoutEscapingSlashes`](writingoptions/withoutescapingslashes.md) — Specifies that the output doesn’t prefix slash characters with escape characters.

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

### Creating JSON Data

- [`data(withJSONObject:options:)`](data(withjsonobject_options_)~d34788.md) — Returns JSON data from a Foundation object.
- [`writeJSONObject(_:to:options:error:)`](writejsonobject(__to_options_error_)~cdce1f.md) — Writes a given JSON object to a stream.
- [`isValidJSONObject(_:)`](isvalidjsonobject(__)~a9ed4b.md) — Returns a Boolean value that indicates whether the serializer can convert a given object to JSON data.
