---
title: "hideInSpotlight"
path: /documentation/appintents/indexedentity/hideinspotlight-7sp5n
url: https://developer.apple.com/documentation/appintents/indexedentity/hideinspotlight-7sp5n
kind: property
module: App Intents
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+"
---

# hideInSpotlight

*Instance Property*

A Boolean value that indicates whether Spotlight prevents the inclusion of the entity in the index.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+

```swift
var hideInSpotlight: Bool { get }
```

## Discussion

When the value of this property is `true`, Spotlight doesn’t include the entity in search results. The default value of this property is `false`.
