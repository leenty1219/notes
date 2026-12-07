---
title: "init(_:subtitle:image:itemsBuilder:)"
path: /documentation/appintents/intentitemsection/init(_:subtitle:image:itemsbuilder:)
url: https://developer.apple.com/documentation/appintents/intentitemsection/init(_:subtitle:image:itemsbuilder:)
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(_:subtitle:image:itemsBuilder:)

*Initializer*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init(_ title: LocalizedStringResource, subtitle: LocalizedStringResource? = nil, image: DisplayRepresentation.Image? = nil, @IntentItem<Result>.Builder itemsBuilder: () -> [IntentItem<Result>])
```
