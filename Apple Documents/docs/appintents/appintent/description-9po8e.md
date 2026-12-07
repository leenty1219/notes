---
title: "description"
path: /documentation/appintents/appintent/description-9po8e
url: https://developer.apple.com/documentation/appintents/appintent/description-9po8e
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# description

*Type Property*

A localized string that describes what the app intent does.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static var description: IntentDescription? { get }
```

## Discussion

If the app intent conforms to a schema, the schema provides a default implementation and value. If you implement this property, the system uses your custom value instead of the default value.
