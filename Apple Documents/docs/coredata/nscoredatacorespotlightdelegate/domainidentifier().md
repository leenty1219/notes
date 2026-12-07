---
title: "domainIdentifier()"
path: /documentation/coredata/nscoredatacorespotlightdelegate/domainidentifier()
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/domainidentifier()
kind: method
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# domainIdentifier()

*Instance Method*

Returns the domain identifier.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
func domainIdentifier() -> String
```

## Discussion

The default value is the persistent store’s identifier.

## See Also

### Configuring the Index

- [`isIndexingEnabled`](isindexingenabled.md) — A Boolean value that indicates whether Core Data is currently updating the Core Spotlight index with the persistent store’s entities.
- [`indexName()`](indexname().md) — Returns the index’s name.
