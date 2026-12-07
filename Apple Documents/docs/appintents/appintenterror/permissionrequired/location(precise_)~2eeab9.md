---
title: "location(precise:)"
path: /documentation/appintents/appintenterror/permissionrequired/location(precise:)
url: https://developer.apple.com/documentation/appintents/appintenterror/permissionrequired/location(precise:)
kind: method
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# location(precise:)

*Type Method*

The person needs to allow the app to access their location.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static func location(precise: Bool = false) -> AppIntentError
```

## Discussion

The error message differs based on whether a person needs to give the app access to their precise or approximate location.
