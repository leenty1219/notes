---
title: "subscript(dynamicMember:)"
path: /documentation/appintents/intentprojection/subscript(dynamicmember:)
url: https://developer.apple.com/documentation/appintents/intentprojection/subscript(dynamicmember:)
kind: subscript
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
final subscript<Value>(dynamicMember keyPath: KeyPath<Intent, Value>) -> Value.UnwrappedType where Value : _IntentValue { get }
```
