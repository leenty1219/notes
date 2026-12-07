---
title: "init(symbol:converter:)"
path: /documentation/foundation/dimension/init(symbol:converter:)
url: https://developer.apple.com/documentation/foundation/dimension/init(symbol:converter:)
kind: init
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(symbol:converter:)

*Initializer*

Initializes a dimensional unit with the symbol and unit converter you specify.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(symbol: String, converter: UnitConverter)
```

## Parameters

- `symbol`: The symbol used to represent the unit.
- `converter`: The unit converter used to represent the unit in terms of the dimension’s base unit.

## Return Value

A new dimensional unit with the specified symbol and unit converter.

## Discussion

This is the designated initializer.
