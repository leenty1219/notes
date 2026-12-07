---
title: "displayRepresentations(for:)"
path: /documentation/appintents/entityquery/displayrepresentations(for:)
url: https://developer.apple.com/documentation/appintents/entityquery/displayrepresentations(for:)
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# displayRepresentations(for:)

*Instance Method*

Returns display representations by identifier.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func displayRepresentations(for identifiers: [Self.Entity.ID]) async throws -> [Self.Entity.ID : DisplayRepresentation]
```

## Discussion

Return full representations; the system materializes only the components it needs (for example, dropping a deferred image when only text is required).

## Default Implementations

### EntityQuery Implementations

- [`displayRepresentations(for:)`](displayrepresentations(for_)-258xs~912925.md) — Returns display representations by identifier.
