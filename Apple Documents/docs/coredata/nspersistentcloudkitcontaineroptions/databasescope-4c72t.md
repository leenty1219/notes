---
title: "databaseScope"
path: /documentation/coredata/nspersistentcloudkitcontaineroptions/databasescope-4c72t
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontaineroptions/databasescope-4c72t
kind: property
module: CoreData
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# databaseScope

*Instance Property*

The database scope — public, private, or shared — to use for a specified store in a persistent CloudKit container.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
var databaseScope: CKDatabase.Scope { get set }
```

## See Also

### Creating Container Options

- [`init(containerIdentifier:)`](init(containeridentifier_)~fb9087.md) — Initializes container options using the given CloudKit container identifier.
- [`containerIdentifier`](containeridentifier.md) — The identifier of the CloudKit container associated with a given store description.
