---
title: "init(string:relativeTo:)"
path: /documentation/foundation/nsurl/init(string:relativeto:)
url: https://developer.apple.com/documentation/foundation/nsurl/init(string:relativeto:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(string:relativeTo:)

*Initializer*

Initializes an NSURL object with a base URL and a relative string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(string URLString: String, relativeTo baseURL: URL?)
```

## Parameters

- `URLString`: The URL string with which to initialize the NSURL object. Linked on or after iOS 17, this method parses `URLString` according to RFC 3986. Linked before iOS 17, this method parses `URLString` according to RFCs 1738 and 1808. `URLString` is interpreted relative to `baseURL`.
- `baseURL`: The base URL for the NSURL object.

## Return Value

An NSURL object initialized with `URLString` and `baseURL`. If `URLString` was malformed, returns `nil`.

## Discussion

This method allows you to create a URL relative to a base path or URL. For example, if you have the URL for a folder on disk and the name of a file within that folder, you can construct a URL for the file by providing the folder’s URL as the base path (with a trailing slash) and the filename as the string part.

> **Important**
>
>  For apps linked on or after iOS 17 and aligned OS versions, [`NSURL`](../nsurl.md) parsing has updated from the obsolete RFC 1738/1808 parsing to the same [RFC 3986](https://www.ietf.org/rfc/rfc3986.txt) parsing as [`NSURLComponents`](../nsurlcomponents.md). This unifies the parsing behaviors of the `NSURL` and `NSURLComponents` APIs. Now, `NSURL` automatically percent- and IDNA-encodes invalid characters to help create a valid URL.

To check if `URLString` is strictly valid according to the RFC, use the new `[NSURL URLWithString:URLString encodingInvalidCharacters:NO]` method. This method leaves all characters as they are and returns `nil` if `URLString` is explicitly invalid.

For apps linked before iOS 17, this method expects `URLString` to contain only characters that are allowed in a properly formed URL. All other characters must be properly percent encoded. Any percent-encoded characters are interpreted using UTF-8 encoding.

[`init(string:relativeTo:)`](init(string_relativeto_)~93cfde.md) is the designated initializer for NSURL.

## See Also

### Related Documentation

- [`NSURL`](../nsurl.md) — An object that represents the location of a resource, such as an item on a remote server or the path to a local file.

### Creating a URL object

- [`init(string:)`](init(string_)~61b880.md) — Initializes an NSURL object with a provided URL string.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates an instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`fileURL(withPath:isDirectory:)`](fileurl(withpath_isdirectory_)~66d88c.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:isDirectory:)`](init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPath:relativeTo:)`](fileurl(withpath_relativeto_)~f9a848.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:relativeTo:)`](init(fileurlwithpath_relativeto_)~74eef8.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:isDirectory:relativeTo:)`](fileurl(withpath_isdirectory_relativeto_)~931e12.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:)`](fileurl(withpath_)~e69fcf.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:)`](init(fileurlwithpath_)~f08a56.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPathComponents:)`](fileurl(withpathcomponents_)~f48d54.md) — Initializes and returns a newly created NSURL object as a file URL with specified path components.
- [`init(resolvingAliasFileAt:options:)`](init(resolvingaliasfileat_options_)~e98dab.md) — Returns a new URL made by resolving the alias file at `url`.
- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)~01fde5.md) — Initializes a newly created NSURL that points to a location specified by resolving bookmark data.
- [`fileURL(withFileSystemRepresentation:isDirectory:relativeTo:)`](fileurl(withfilesystemrepresentation_isdirectory_relativeto_)~5d9d1b.md) — Returns a new URL object initialized with a C string representing a local file system path.
- [`getFileSystemRepresentation(_:maxLength:)`](getfilesystemrepresentation(__maxlength_)~d7197a.md) — Fills the provided buffer with a C string representing a local file system path.
