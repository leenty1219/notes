---
title: "createPublisher"
path: /documentation/combine/deferred/createpublisher
url: https://developer.apple.com/documentation/combine/deferred/createpublisher
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# createPublisher

*Instance Property*

The closure to execute when this deferred publisher receives a subscription.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let createPublisher: () -> DeferredPublisher
```

## Discussion

The publisher returned by this closure immediately receives the incoming subscription.
