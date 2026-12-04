---
title: "init(identifier:asyncGetter:)"
path: /documentation/appintents/entityproperty/init(identifier:asyncgetter:)-5eiyw
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:asyncgetter:)-5eiyw
kind: init
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(identifier:asyncGetter:)

*Initializer*

Creates an app intent entity property.  Do not call this directly, use @ComputedProperty or @DeferredProperty

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
convenience init<Entity>(identifier: String, asyncGetter: @escaping @Sendable (Entity) async throws -> Value) where Entity : AppEntity
```

## Parameters

- `identifier`: The identifier of the property
- `asyncGetter`: The getter reference for the property
