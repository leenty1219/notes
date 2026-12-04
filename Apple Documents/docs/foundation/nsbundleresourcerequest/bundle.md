---
title: "bundle"
path: /documentation/foundation/nsbundleresourcerequest/bundle
url: https://developer.apple.com/documentation/foundation/nsbundleresourcerequest/bundle
kind: property
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# bundle

*Instance Property*

A reference to the bundle used for storing the downloaded resources. (read-only)

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
var bundle: Bundle { get }
```

## Discussion

This value is either the main bundle or the one specified in the call to [`init(tags:bundle:)`](init(tags_bundle_)~012fb5.md). It is valid as soon as the [`NSBundleResourceRequest`](../nsbundleresourcerequest.md) object is created.

## See Also

### Accessing the configuration

- [`tags`](tags.md) — A set of strings, with each string specifying a tag used to mark on-demand resources managed by the request. (read-only) *(deprecated)*
