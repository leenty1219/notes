---
title: "init(entities:)"
path: /documentation/appintents/entitycollection/init(entities:)
url: https://developer.apple.com/documentation/appintents/entitycollection/init(entities:)
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(entities:)

*Initializer*

Creates a new entity identifier collection from entities.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(entities: [Entity])
```

## Parameters

- `entities`: The entities to add to the collection.

## Discussion

This initializer adds the identifier for each entity to the collection and caches the entity instances for fast retrieval later.
