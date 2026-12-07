---
title: "init(_:symbolName:in:)"
path: /documentation/avfoundation/avcaptureslider/init(_:symbolname:in:)
url: https://developer.apple.com/documentation/avfoundation/avcaptureslider/init(_:symbolname:in:)
kind: init
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# init(_:symbolName:in:)

*Initializer*

Creates a continuous slider control that selects a value from a bounded range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
@nonobjc convenience init(_ localizedTitle: String, symbolName: String, in range: ClosedRange<Float>)
```

## Parameters

- `localizedTitle`: A localized title that describes the slider’s action.
- `symbolName`: A symbol name from the SF Symbols library.
- `range`: A bounded range of floating point values.

## Discussion

Use continuous sliders when your use case supports selecting any value in the specified range.

## See Also

### Creating a slider

- [`init(_:symbolName:in:step:)`](init(__symbolname_in_step_)~591f8b.md) — Creates a discrete slider control that selects a stepped value from a bounded range.
- [`init(_:symbolName:values:)`](init(__symbolname_values_)~6ebca6.md) — Creates a discrete slider control that selects a value from a list.
