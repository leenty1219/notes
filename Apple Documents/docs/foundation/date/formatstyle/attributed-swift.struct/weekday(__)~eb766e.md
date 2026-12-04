---
title: "weekday(_:)"
path: /documentation/foundation/date/formatstyle/attributed-swift.struct/weekday(_:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/attributed-swift.struct/weekday(_:)
kind: method
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# weekday(_:)

*Instance Method*

Change the representation of the weekday in the format.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
func weekday(_ format: Date.FormatStyle.Symbol.Weekday = .abbreviated) -> Date.FormatStyle.Attributed
```

## Parameters

- `format`: Set the symbol representation or pass `nil` to remove it.
