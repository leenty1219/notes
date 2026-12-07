---
title: "indexName()"
path: /documentation/coredata/nscoredatacorespotlightdelegate/indexname()
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/indexname()
kind: method
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# indexName()

*Instance Method*

Returns the index’s name.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
func indexName() -> String?
```

## Discussion

The default value is `nil`.

## See Also

### Configuring the Index

- [`isIndexingEnabled`](isindexingenabled.md) — A Boolean value that indicates whether Core Data is currently updating the Core Spotlight index with the persistent store’s entities.
- [`domainIdentifier()`](domainidentifier().md) — Returns the domain identifier.
