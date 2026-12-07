---
title: "entityIdentifier(for:)"
path: /documentation/appintents/syncableentityidentifier/entityidentifier(for:)
url: https://developer.apple.com/documentation/appintents/syncableentityidentifier/entityidentifier(for:)
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# entityIdentifier(for:)

*Type Method*

Creates an identifier from a string representation.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static func entityIdentifier(for string: String) -> SyncableEntityIdentifier<LocalID, StableID>?
```

## Parameters

- `string`: The string representation

## Return Value

An identifier with local ID set, or `nil` if parsing fails

## Discussion

Attempts to parse the string as a local ID. The stable ID is not populated during deserialization - it should be populated by queries when fetching entities.
