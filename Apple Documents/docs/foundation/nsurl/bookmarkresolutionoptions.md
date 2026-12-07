---
title: "NSURL.BookmarkResolutionOptions"
path: /documentation/foundation/nsurl/bookmarkresolutionoptions
url: https://developer.apple.com/documentation/foundation/nsurl/bookmarkresolutionoptions
kind: struct
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURL.BookmarkResolutionOptions

*Structure*

Options used when resolving bookmark data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct BookmarkResolutionOptions
```

## Overview

When resolving a bookmark, use bitwise `OR` operators to combine the options you want to specify, and provide them to the `options` parameter of the [`URLByResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:error:`](urlbyresolvingbookmarkdata_options_relativetourl_bookmarkdataisstale_error_~fb13d1.md) method.

### Version-Notes

Security-scoped bookmarks are not available in versions of macOS prior to OS X 10.7.3.

## Topics

### Initializers

- [`init(rawValue:)`](bookmarkresolutionoptions/init(rawvalue_)~856649.md) — Initializes a new resolution options structure.

### Constants

- [`withoutUI`](bookmarkresolutionoptions/withoutui.md) — Specifies that no UI feedback should accompany resolution of the bookmark data.
- [`withoutMounting`](bookmarkresolutionoptions/withoutmounting.md) — Specifies that no volume should be mounted during resolution of the bookmark data.
- [`withSecurityScope`](bookmarkresolutionoptions/withsecurityscope.md) — Specifies that the security scope, applied to the bookmark when it was created, should be used during resolution of the bookmark data.
- [`withoutImplicitStartAccessing`](bookmarkresolutionoptions/withoutimplicitstartaccessing.md) — A property that specifies that resolution doesn’t implicitly start accessing the ephemeral security-scoped resource.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Working with Bookmark Data

- [`bookmarkData(withContentsOf:)`](bookmarkdata(withcontentsof_)~9b604e.md) — Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.
- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns a bookmark for the URL, created with specified options and resource values.
- [`resourceValues(forKeys:fromBookmarkData:)`](resourcevalues(forkeys_frombookmarkdata_)~605790.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`writeBookmarkData(_:to:options:)`](writebookmarkdata(__to_options_)~c8e319.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`startAccessingSecurityScopedResource()`](startaccessingsecurityscopedresource().md) — In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.
- [`stopAccessingSecurityScopedResource()`](stopaccessingsecurityscopedresource().md) — In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.
- [`NSURL.BookmarkFileCreationOptions`](bookmarkfilecreationoptions.md) — Options used when creating file bookmark data
- [`NSURL.BookmarkCreationOptions`](bookmarkcreationoptions.md) — Options used when creating bookmark data.
