---
title: "identifier"
path: /documentation/appintents/entityidentifier/identifier
url: https://developer.apple.com/documentation/appintents/entityidentifier/identifier
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# identifier

*Instance Property*

Value uniquely identifying the entity instance within its type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
let identifier: String
```

## See Also

### Getting the identifier details

- [`entityType`](entitytype.md) — The type of `AppEntity` represented by this identifier
- [`valueMaximumLength`](valuemaximumlength.md) — Maximum allowed length for the `identifier` value. This is a constraint imposed by the system and thus forces us to truncate the identifier if it exceeds the maximum length.
