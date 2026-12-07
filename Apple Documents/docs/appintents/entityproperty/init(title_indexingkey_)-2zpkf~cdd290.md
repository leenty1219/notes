---
title: "init(title:indexingKey:)"
path: /documentation/appintents/entityproperty/init(title:indexingkey:)-2zpkf
url: https://developer.apple.com/documentation/appintents/entityproperty/init(title:indexingkey:)-2zpkf
kind: init
module: App Intents
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# init(title:indexingKey:)

*Initializer*

Creates an app intent entity property.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
convenience init(title: LocalizedStringResource, indexingKey: PartialKeyPath<CSSearchableItemAttributeSet>)
```

## Parameters

- `title`: A word or short phrase summarizing this property.
- `indexingKey`: A Spotlight attribute set key mapping for this property.
