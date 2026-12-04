---
title: "init(tags:bundle:)"
path: /documentation/foundation/nsbundleresourcerequest/init(tags:bundle:)
url: https://developer.apple.com/documentation/foundation/nsbundleresourcerequest/init(tags:bundle:)
kind: init
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# init(tags:bundle:)

*Initializer*

Initializes a resource request for managing the on-demand resources marked with any of the set of specified tags. The managed resources are loaded into the specified bundle.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
init(tags: Set<String>, bundle: Bundle)
```

## Parameters

- `tags`: A set of strings, with each string specifying a tag assigned to resources stored in `bundle`. The value must not be `nil`.
- `bundle`: The bundle used to store the loaded resources. Pass `nil` for the main bundle. The bundle must be the same as the one used in the Xcode project for all the resources marked with the specified tags.

## Return Value

The initialized resource request.

## See Also

### Initializing a resource request

- [`init(tags:)`](init(tags_)~fefbb6.md) — Initializes a resource request for managing the on-demand resources marked with any of the set of specified tags. The managed resources are loaded into the main bundle. *(deprecated)*
