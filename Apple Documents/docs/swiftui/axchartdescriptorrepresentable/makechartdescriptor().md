---
title: "makeChartDescriptor()"
path: /documentation/swiftui/axchartdescriptorrepresentable/makechartdescriptor()
url: https://developer.apple.com/documentation/swiftui/axchartdescriptorrepresentable/makechartdescriptor()
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# makeChartDescriptor()

*Instance Method*

Create the `AXChartDescriptor` for this view, and return it.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func makeChartDescriptor() -> AXChartDescriptor
```

## Discussion

This will be called once per identity of your `View`. It will not be run again unless the identity of your `View` changes. If you need to update the `AXChartDescriptor` based on changes in your `View`, or in the `Environment`, implement `updateChartDescriptor`. This method will only be called if / when accessibility needs the `AXChartDescriptor` of your view, for VoiceOver.

## See Also

### Managing a descriptor

- [`updateChartDescriptor(_:)`](updatechartdescriptor(__)~a68bd0.md) — Update the existing `AXChartDescriptor` for your view, based on changes in your view or in the `Environment`.
