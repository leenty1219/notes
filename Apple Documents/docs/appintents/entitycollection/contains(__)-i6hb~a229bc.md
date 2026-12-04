---
title: "contains(_:)"
path: /documentation/appintents/entitycollection/contains(_:)-i6hb
url: https://developer.apple.com/documentation/appintents/entitycollection/contains(_:)-i6hb
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# contains(_:)

*Instance Method*

Returns a Boolean value that indicates whether the collection contains the specified entity identifier.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func contains(_ identifier: Entity.ID) -> Bool
```

## Return Value

`true` if the identifier is in the collection, or `false` if it isn’t.

## Discussion

- Parameter:

  - identifier: The identifier to look for in the collection.
