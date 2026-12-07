---
title: "init(persistentIdentifier:bundleIdentifier:)"
path: /documentation/appintents/attributedtypeidentifier/init(persistentidentifier:bundleidentifier:)
url: https://developer.apple.com/documentation/appintents/attributedtypeidentifier/init(persistentidentifier:bundleidentifier:)
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(persistentIdentifier:bundleIdentifier:)

*Initializer*

Creates a new attributed type identifier.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(persistentIdentifier: String, bundleIdentifier: String? = nil)
```

## Parameters

- `persistentIdentifier`: The persistent identifier for the entity type, typically the struct name.
- `bundleIdentifier`: The optional bundle identifier that contains this entity type.
