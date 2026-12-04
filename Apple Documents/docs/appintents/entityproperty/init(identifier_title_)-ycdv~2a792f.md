---
title: "init(identifier:title:)"
path: /documentation/appintents/entityproperty/init(identifier:title:)-ycdv
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:title:)-ycdv
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(identifier:title:)

*Initializer*

Creates an app intent entity property.  Do not call this directly, use @ComputedProperty or @DeferredProperty

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
convenience init(identifier: String, title: LocalizedStringResource)
```

## Parameters

- `identifier`: The identifier of the property
- `title`: A word or short phrase summarizing this property.
