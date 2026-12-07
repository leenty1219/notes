---
title: "maximumDepth"
path: /documentation/coremotion/cmwatersubmersionmanager/maximumdepth
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmanager/maximumdepth
kind: property
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# maximumDepth

*Instance Property*

The maximum depth supported by the water submersion manager.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var maximumDepth: Measurement<UnitLength>? { get }
```

## Discussion

To access data for dives with a maximum depth of 6 m, add the Shallow Depth and Pressure capability to your app. For more information, see [Adding capabilities to your app](../../xcode/adding-capabilities-to-your-app.md).

To enable a maximum depth of 40 m, you must apply for the full Submerged Depth and Pressure entitlement. For more information, see [Express interest in the Submerged Depth and Pressure API](https://developer.apple.com/contact/request/submerged-depth-pressure-api/).
