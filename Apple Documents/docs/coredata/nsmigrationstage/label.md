---
title: "label"
path: /documentation/coredata/nsmigrationstage/label
url: https://developer.apple.com/documentation/coredata/nsmigrationstage/label
kind: property
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# label

*Instance Property*

The textual description of the migration stage’s purpose.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var label: String! { get set }
```

## Discussion

Persistent history tracking, if enabled, records the label for later use. The default value is an empty string.
