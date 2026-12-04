---
title: "NSURL.BookmarkCreationOptions"
path: /documentation/foundation/nsurl/bookmarkcreationoptions
url: https://developer.apple.com/documentation/foundation/nsurl/bookmarkcreationoptions
kind: struct
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURL.BookmarkCreationOptions

*Structure*

Options used when creating bookmark data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct BookmarkCreationOptions
```

## Overview

When creating a bookmark, use bitwise `OR` operators to combine the options you want to specify, and provide them to the `options` parameter of the [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) method.

> **Note**
>
>  Security-scoped bookmarks aren’t available in versions of macOS prior to 10.7.3.

## Topics

### Creating a bookmark creation option

- [`init(rawValue:)`](bookmarkcreationoptions/init(rawvalue_)~856649.md) — Initializes a new bookmark creation options structure.

### Options

- [`minimalBookmark`](bookmarkcreationoptions/minimalbookmark.md) — Specifies that when creating a bookmark, it includes minimal information.
- [`suitableForBookmarkFile`](bookmarkcreationoptions/suitableforbookmarkfile.md) — Specifies that the bookmark data includes the required properties for creating Finder alias files.
- [`withSecurityScope`](bookmarkcreationoptions/withsecurityscope.md) — Specifies that when creating a security-scoped bookmark, upon resolution, it provides a security-scoped URL allowing read/write access to a file-system resource.
- [`securityScopeAllowOnlyReadAccess`](bookmarkcreationoptions/securityscopeallowonlyreadaccess.md) — Specifies that when creating a security-scoped bookmark, upon resolution, it provides a security-scoped URL allowing read-only access to a file-system resource.
- [`withoutImplicitSecurityScope`](bookmarkcreationoptions/withoutimplicitsecurityscope.md) — Prevents inclusion of a bookmark’s implicit ephemeral security scope, when creating one without security scope.
- [`preferFileIDResolution`](bookmarkcreationoptions/preferfileidresolution.md) — Specifies that when creating a bookmark, upon resolution, its embedded file ID takes precedence over other sources of information (file system path, for example) when there’s a conflict. *(deprecated)*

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
- [`NSURL.BookmarkResolutionOptions`](bookmarkresolutionoptions.md) — Options used when resolving bookmark data.
