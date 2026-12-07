---
title: "init(title:indexingKey:)"
path: /documentation/appintents/entityproperty/init(title:indexingkey:)-6f87j
url: https://developer.apple.com/documentation/appintents/entityproperty/init(title:indexingkey:)-6f87j
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(title:indexingKey:)

*Initializer*

Creates an app intent entity property.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
convenience init(title: LocalizedStringResource, indexingKey: PartialKeyPath<CSSearchableItemAttributeSet>)
```

## Parameters

- `title`: A word or short phrase summarizing this property.
- `indexingKey`: A Spotlight attribute set key mapping for this property.
