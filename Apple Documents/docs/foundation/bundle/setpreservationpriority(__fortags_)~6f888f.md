---
title: "setPreservationPriority(_:forTags:)"
path: /documentation/foundation/bundle/setpreservationpriority(_:fortags:)
url: https://developer.apple.com/documentation/foundation/bundle/setpreservationpriority(_:fortags:)
kind: method
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# setPreservationPriority(_:forTags:)

*Instance Method*

A hint to the system of the relative order for purging tagged sets of resources in the bundle.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func setPreservationPriority(_ priority: Double, forTags tags: Set<String>)
```

## Parameters

- `priority`: A number specifying the relative priority of preserving the resources in the group specified by `tag`.

  Possible values are between `0.0` and `1.0`. The default is `0.0`. The system will attempt to purge resources with lower priorities first.
- `tags`: A set of tag names specifying resources stored in the bundle. Must not be `nil`. An exception is thrown if any of the tags in the set do not exist in your app.

## See Also

### Managing preservation priority for on-demand resources

- [`preservationPriority(forTag:)`](preservationpriority(fortag_)~724192.md) — Returns the current preservation priority for the specified tag. *(deprecated)*
