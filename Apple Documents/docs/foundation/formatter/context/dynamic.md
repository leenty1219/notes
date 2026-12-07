---
title: "Formatter.Context.dynamic"
path: /documentation/foundation/formatter/context/dynamic
url: https://developer.apple.com/documentation/foundation/formatter/context/dynamic
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Formatter.Context.dynamic

*Case*

A formatting context determined automatically at runtime.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case dynamic
```

## Discussion

A [`Formatter.Context.dynamic`](dynamic.md) context is automatically determined to be one of the following: [`Formatter.Context.standalone`](standalone.md), [`Formatter.Context.beginningOfSentence`](beginningofsentence.md), or [`Formatter.Context.middleOfSentence`](middleofsentence.md).

When used in combination with [`stringWithFormat:`](../../nsstring/stringwithformat_~bb18ee.md), the formatter returns a string proxy, formats the string using [`Formatter.Context.unknown`](unknown.md), determines context based on the proxy string’s location, and then reformats the string accordingly.

## See Also

### Constants

- [`Formatter.Context.unknown`](unknown.md) — An unknown formatting context.
- [`Formatter.Context.standalone`](standalone.md) — The formatting context for stand-alone usage.
- [`Formatter.Context.listItem`](listitem.md) — The formatting context for a list or menu item.
- [`Formatter.Context.beginningOfSentence`](beginningofsentence.md) — The formatting context for the beginning of a sentence.
- [`Formatter.Context.middleOfSentence`](middleofsentence.md) — The formatting context for the middle of a sentence.
