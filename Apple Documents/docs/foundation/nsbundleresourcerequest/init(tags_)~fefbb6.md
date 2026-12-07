---
title: "init(tags:)"
path: /documentation/foundation/nsbundleresourcerequest/init(tags:)
url: https://developer.apple.com/documentation/foundation/nsbundleresourcerequest/init(tags:)
kind: init
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# init(tags:)

*Initializer*

Initializes a resource request for managing the on-demand resources marked with any of the set of specified tags. The managed resources are loaded into the main bundle.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
convenience init(tags: Set<String>)
```

## Parameters

- `tags`: A set of strings, with each string specifying a tag assigned to resources stored in the main bundle. The value must not be `nil`.

## Return Value

The initialized resource request.

## See Also

### Related Documentation

- [`Bundle`](../bundle.md) — A representation of the code and resources stored in a bundle directory on disk.
- [On-Demand Resources Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/On_Demand_Resources_Guide/index.html#//apple_ref/doc/uid/TP40015083)

### Initializing a resource request

- [`init(tags:bundle:)`](init(tags_bundle_)~012fb5.md) — Initializes a resource request for managing the on-demand resources marked with any of the set of specified tags. The managed resources are loaded into the specified bundle. *(deprecated)*
