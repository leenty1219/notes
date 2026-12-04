---
title: "init(identifier:title:asyncGetter:)"
path: /documentation/appintents/entityproperty/init(identifier:title:asyncgetter:)-1bnq3
url: https://developer.apple.com/documentation/appintents/entityproperty/init(identifier:title:asyncgetter:)-1bnq3
kind: init
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(identifier:title:asyncGetter:)

*Initializer*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
convenience init<Entity>(identifier: String, title: LocalizedStringResource, asyncGetter: @escaping @Sendable (Entity) async throws -> Value) where Entity : AppEntity
```
