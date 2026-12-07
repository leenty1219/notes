---
title: "entityIdentifierString"
path: /documentation/appintents/syncableentityidentifier/entityidentifierstring
url: https://developer.apple.com/documentation/appintents/syncableentityidentifier/entityidentifierstring
kind: property
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# entityIdentifierString

*Instance Property*

Returns the string representation of this identifier’s local ID.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
var entityIdentifierString: String { get }
```

## Return Value

The local ID’s string representation

## Discussion

This method requires a local ID to be present. Stable-only identifiers (created via the `@_spi(_)` initializer) should not have this method called.

> **Precondition**
>
> The identifier must have a local ID
