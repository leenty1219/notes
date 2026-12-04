---
title: "CSSuggestion.SuggestionKind"
path: /documentation/corespotlight/cssuggestion/suggestionkind-swift.enum
url: https://developer.apple.com/documentation/corespotlight/cssuggestion/suggestionkind-swift.enum
kind: enum
module: Core Spotlight
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# CSSuggestion.SuggestionKind

*Enumeration*

The suggestion type that determines how the system handles a suggestion.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
enum SuggestionKind
```

## Overview

Suggestions that the system returns from the query handler have [`CSSuggestion.SuggestionKind.default`](suggestionkind-swift.enum/default.md).

## Topics

### Suggestion types

- [`CSSuggestion.SuggestionKind.none`](suggestionkind-swift.enum/none.md) — Blocks the system from displaying the suggestion.
- [`CSSuggestion.SuggestionKind.custom`](suggestionkind-swift.enum/custom.md) — Sorts the custom suggestions together.
- [`CSSuggestion.SuggestionKind.default`](suggestionkind-swift.enum/default.md) — Displays the suggestion normally.

### Initializers

- [`init(rawValue:)`](suggestionkind-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting suggestion attributes

- [`localizedAttributedSuggestion`](localizedattributedsuggestion-3ssly.md) — An attributed string for the localized suggestion.
- [`suggestionKind`](suggestionkind-swift.property.md) — The type of suggestion.
