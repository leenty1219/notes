---
title: "contentIdentifier"
path: /documentation/appintents/targetcontentprovidingintent/contentidentifier-4cvg3
url: https://developer.apple.com/documentation/appintents/targetcontentprovidingintent/contentidentifier-4cvg3
kind: property
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# contentIdentifier

*Instance Property*

A custom string your app uses to identify the app intent.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
var contentIdentifier: String { get }
```

## Discussion

The protocol provides a default implementation of this property and sets its value to the name of the app intent type. You can also reimplement this property to provide a custom value for your app intent.
