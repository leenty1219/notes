---
title: "bundle"
path: /documentation/foundation/localizedstringresource/bundle
url: https://developer.apple.com/documentation/foundation/localizedstringresource/bundle
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# bundle

*Instance Property*

The bundle containing the table’s strings file.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var bundle: LocalizedStringResource.BundleDescription { get }
```

## See Also

### Accessing resource properties

- [`key`](key.md) — The key to use to look up a localized string.
- [`defaultValue`](defaultvalue.md) — The resource’s default value.
- [`table`](table.md) — The name of the table containing the key-value pairs.
- [`LocalizedStringResource.BundleDescription`](bundledescription.md) — The location of a bundle to use for looking up localized strings, such as the main bundle, or a bundle at a specific file URL.
- [`locale`](locale.md) — The locale to use to look up the localized string from the string resource.
