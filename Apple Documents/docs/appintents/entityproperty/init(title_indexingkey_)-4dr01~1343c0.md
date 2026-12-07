---
title: "init(title:indexingKey:)"
path: /documentation/appintents/entityproperty/init(title:indexingkey:)-4dr01
url: https://developer.apple.com/documentation/appintents/entityproperty/init(title:indexingkey:)-4dr01
kind: init
module: App Intents
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+"
---

# init(title:indexingKey:)

*Initializer*

Creates an app intent entity property.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+

```swift
convenience init(title: LocalizedStringResource, indexingKey: PartialKeyPath<CSSearchableItemAttributeSet>)
```

## Parameters

- `title`: A word or short phrase summarizing this property.
- `indexingKey`: A Spotlight attribute set key mapping for this property.
