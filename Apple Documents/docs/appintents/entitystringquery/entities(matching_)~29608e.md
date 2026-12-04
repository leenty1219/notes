---
title: "entities(matching:)"
path: /documentation/appintents/entitystringquery/entities(matching:)
url: https://developer.apple.com/documentation/appintents/entitystringquery/entities(matching:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# entities(matching:)

*Instance Method*

Retrieves instances by string.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func entities(matching string: String) async throws -> Self.Result
```

## Parameters

- `string`: “Name” used to refer to an entity instance (or a set thereof).
