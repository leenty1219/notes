---
title: "entityType"
path: /documentation/appintents/entityidentifier/entitytype
url: https://developer.apple.com/documentation/appintents/entityidentifier/entitytype
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# entityType

*Instance Property*

The type of `AppEntity` represented by this identifier

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
let entityType: any AppEntity.Type
```

## See Also

### Getting the identifier details

- [`identifier`](identifier.md) — Value uniquely identifying the entity instance within its type.
- [`valueMaximumLength`](valuemaximumlength.md) — Maximum allowed length for the `identifier` value. This is a constraint imposed by the system and thus forces us to truncate the identifier if it exceeds the maximum length.
