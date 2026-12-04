---
title: "CSSearchQueryContext.SourceOptions"
path: /documentation/corespotlight/cssearchquerycontext/sourceoptions-swift.struct
url: https://developer.apple.com/documentation/corespotlight/cssearchquerycontext/sourceoptions-swift.struct
kind: struct
module: Core Spotlight
platforms: "macOS 13.0+"
---

# CSSearchQueryContext.SourceOptions

*Structure*

The query source options to allow or deny Mail messages in the search.

**Availability:** macOS 13.0+

```swift
struct SourceOptions
```

## Topics

### Search options

- [`allowMail`](sourceoptions-swift.struct/allowmail.md) — The query allows Mail messages in the search.

### Initializers

- [`init(rawValue:)`](sourceoptions-swift.struct/init(rawvalue_)~856649.md)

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

### Configuring search behavior

- [`fetchAttributes`](fetchattributes.md) — The attributes the system fetches for the searchable items.
- [`keyboardLanguage`](keyboardlanguage.md) — The language used for the query.
- [`sourceOptions`](sourceoptions-swift.property.md) — The query source options to allow or deny Mail messages in the search.
