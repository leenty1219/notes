---
title: "init(title:subtitle:synonyms:image:)"
path: /documentation/appintents/displayrepresentation/init(title:subtitle:synonyms:image:)
url: https://developer.apple.com/documentation/appintents/displayrepresentation/init(title:subtitle:synonyms:image:)
kind: init
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(title:subtitle:synonyms:image:)

*Initializer*

Creates a display representation whose image is produced lazily by the given closure.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(title: LocalizedStringResource, subtitle: LocalizedStringResource? = nil, synonyms: [LocalizedStringResource] = [], image: @escaping @Sendable () async throws -> DisplayRepresentation.Image?)
```
