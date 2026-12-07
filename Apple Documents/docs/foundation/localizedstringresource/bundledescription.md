---
title: "LocalizedStringResource.BundleDescription"
path: /documentation/foundation/localizedstringresource/bundledescription
url: https://developer.apple.com/documentation/foundation/localizedstringresource/bundledescription
kind: enum
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# LocalizedStringResource.BundleDescription

*Enumeration*

The location of a bundle to use for looking up localized strings, such as the main bundle, or a bundle at a specific file URL.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum BundleDescription
```

## Topics

### Bundle descriptions

- [`LocalizedStringResource.BundleDescription.main`](bundledescription/main.md) — The app’s main bundle.
- [`LocalizedStringResource.BundleDescription.atURL(_:)`](bundledescription/aturl(__)~4670b9.md) — A bundle located at a specific file URL.
- [`LocalizedStringResource.BundleDescription.forClass(_:)`](bundledescription/forclass(__)~ac9c88.md) — The bundle for a specific class.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing resource properties

- [`key`](key.md) — The key to use to look up a localized string.
- [`defaultValue`](defaultvalue.md) — The resource’s default value.
- [`table`](table.md) — The name of the table containing the key-value pairs.
- [`bundle`](bundle.md) — The bundle containing the table’s strings file.
- [`locale`](locale.md) — The locale to use to look up the localized string from the string resource.
