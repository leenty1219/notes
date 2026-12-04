---
title: "JSONSerialization.ReadingOptions"
path: /documentation/foundation/jsonserialization/readingoptions
url: https://developer.apple.com/documentation/foundation/jsonserialization/readingoptions
kind: struct
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONSerialization.ReadingOptions

*Structure*

Options used when creating Foundation objects from JSON data.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct ReadingOptions
```

## Overview

Use these options when parsing JSON with [`jsonObject(with:options:)`](jsonobject(with_options_)-8demi~204c3f.md) and [`jsonObject(with:options:)`](jsonobject(with_options_)-3afap~2097e2.md).

## Topics

### Creating a Reading Options Instance

- [`init(rawValue:)`](readingoptions/init(rawvalue_)~856649.md) — Creates a set of JSON formatting options from an integer that represents those options.

### Reading Options

- [`mutableContainers`](readingoptions/mutablecontainers.md) — Specifies that arrays and dictionaries in the returned object are mutable.
- [`mutableLeaves`](readingoptions/mutableleaves.md) — Specifies that leaf strings in the JSON object graph are mutable.
- [`fragmentsAllowed`](readingoptions/fragmentsallowed.md) — Specifies that the parser allows top-level objects that aren’t arrays or dictionaries.
- [`json5Allowed`](readingoptions/json5allowed.md) — Specifies that reading serialized JSON data supports the JSON5 syntax.
- [`topLevelDictionaryAssumed`](readingoptions/topleveldictionaryassumed.md) — Specifies that the parser assumes the top level of the JSON data is a dictionary, even if it doesn’t begin and end with curly braces.
- [`allowFragments`](readingoptions/allowfragments.md) — A deprecated option that specifies that the parser should allow top-level objects that aren’t arrays or dictionaries. *(deprecated)*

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

### Creating a JSON Object

- [`jsonObject(with:options:)`](jsonobject(with_options_)-8demi~204c3f.md) — Returns a Foundation object from given JSON data.
- [`jsonObject(with:options:)`](jsonobject(with_options_)-3afap~2097e2.md) — Returns a Foundation object from JSON data in a given stream.
