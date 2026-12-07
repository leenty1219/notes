---
title: "url"
path: /documentation/coredata/nspersistentstore/url
url: https://developer.apple.com/documentation/coredata/nspersistentstore/url
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# url

*Instance Property*

The URL for the persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var url: URL? { get set }
```

## Discussion

To alter the location of a store, send the persistent store coordinator a [`setURL(_:for:)`](../nspersistentstorecoordinator/seturl(__for_)~4986cd.md) message.

## See Also

### Managing Store Attributes

- [`identifier`](identifier.md) — The unique identifier for the persistent store.
- [`isReadOnly`](isreadonly.md) — A Boolean value that indicates whether the persistent store is read-only.
