---
title: "init(_:strategy:)"
path: /documentation/foundation/datecomponents/init(_:strategy:)-84m93
url: https://developer.apple.com/documentation/foundation/datecomponents/init(_:strategy:)-84m93
kind: init
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(_:strategy:)

*Initializer*

Creates a new `DateComponents` by parsing the given representation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<T>(_ value: T.ParseInput, strategy: T) throws where T : ParseStrategy, T.ParseOutput == DateComponents
```

## Parameters

- `value`: A representation of a date. The type of the representation is specified by `ParseStrategy.ParseInput`.
- `strategy`: The parse strategy to parse `value` whose `ParseOutput` is `DateComponents`.
