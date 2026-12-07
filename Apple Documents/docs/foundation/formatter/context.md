---
title: "Formatter.Context"
path: /documentation/foundation/formatter/context
url: https://developer.apple.com/documentation/foundation/formatter/context
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Formatter.Context

*Enumeration*

The formatting context for a formatter.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Context
```

## Overview

Use formatting contexts to specify where the result of formatting will appear, so that the formatter can provide the most appropriate result.

For example, when formatting a date or date symbol for a French locale, you want the month name to be capitalized if it appears at the beginning of the sentence (“Juin est mon mois de naissance”), but not if it appears elsewhere (“Mon mois de naissance est juin”).

If the formatting context isn’t known ahead of time, specify [`Formatter.Context.dynamic`](context/dynamic.md) to have the system determine the context automatically.

## Topics

### Constants

- [`Formatter.Context.unknown`](context/unknown.md) — An unknown formatting context.
- [`Formatter.Context.dynamic`](context/dynamic.md) — A formatting context determined automatically at runtime.
- [`Formatter.Context.standalone`](context/standalone.md) — The formatting context for stand-alone usage.
- [`Formatter.Context.listItem`](context/listitem.md) — The formatting context for a list or menu item.
- [`Formatter.Context.beginningOfSentence`](context/beginningofsentence.md) — The formatting context for the beginning of a sentence.
- [`Formatter.Context.middleOfSentence`](context/middleofsentence.md) — The formatting context for the middle of a sentence.

### Initializers

- [`init(rawValue:)`](context/init(rawvalue_)~856649.md)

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

- [`Formatter.UnitStyle`](unitstyle.md) — Specifies the width of the unit, determining the textual representation.
