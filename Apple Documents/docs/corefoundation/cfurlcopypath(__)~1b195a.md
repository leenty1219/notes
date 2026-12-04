---
title: "CFURLCopyPath(_:)"
path: /documentation/corefoundation/cfurlcopypath(_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcopypath(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLCopyPath(_:)

*Function*

Returns the path portion of a given URL.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLCopyPath(_ anURL: CFURL!) -> CFString!
```

## Parameters

- `anURL`: The `CFURL` object to examine.

## Return Value

The path of `anURL`, or `NULL` if the URL cannot be decomposed (doesn’t conform to RFC 1808). Ownership follows the create rule. See [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This function does not resolve the URL against its base, nor does it replace percent escape sequences. This function’s return value includes any leading slash (giving the path the normal POSIX appearance), if present. If this behavior is not appropriate, use [`CFURLCopyStrictPath(_:_:)`](cfurlcopystrictpath(____)~97f796.md) whose return value omits any leading slash. You may also want to use the function [`CFURLCopyFileSystemPath(_:_:)`](cfurlcopyfilesystempath(____)~530625.md), which returns the URL’s path as a file system path for the given path style. If the path is to be passed to file system calls, you may also want to use the function [`CFURLGetFileSystemRepresentation(_:_:_:_:)`](cfurlgetfilesystemrepresentation(________)~0b7e39.md), which returns a C string.

## See Also

### Accessing the Parts of a URL

- [`CFURLCanBeDecomposed(_:)`](cfurlcanbedecomposed(__)~b1becf.md) — Determines if the given URL conforms to RFC 1808 and therefore can be decomposed.
- [`CFURLCopyFileSystemPath(_:_:)`](cfurlcopyfilesystempath(____)~530625.md) — Returns the path portion of a given URL.
- [`CFURLCopyFragment(_:_:)`](cfurlcopyfragment(____)~1a6366.md) — Returns the fragment from a given URL.
- [`CFURLCopyHostName(_:)`](cfurlcopyhostname(__)~07be1d.md) — Returns the host name of a given URL.
- [`CFURLCopyLastPathComponent(_:)`](cfurlcopylastpathcomponent(__)~1ae3ed.md) — Returns the last path component of a given URL.
- [`CFURLCopyNetLocation(_:)`](cfurlcopynetlocation(__)~2b5cd9.md) — Returns the net location portion of a given URL.
- [`CFURLCopyParameterString(_:_:)`](cfurlcopyparameterstring(____)~9e31d9.md) — Returns the parameter string from a given URL. *(deprecated)*
- [`CFURLCopyPassword(_:)`](cfurlcopypassword(__)~d52070.md) — Returns the password of a given URL.
- [`CFURLCopyPathExtension(_:)`](cfurlcopypathextension(__)~6daeb1.md) — Returns the path extension of a given URL.
- [`CFURLCopyQueryString(_:_:)`](cfurlcopyquerystring(____)~3a3737.md) — Returns the query string of a given URL.
- [`CFURLCopyResourceSpecifier(_:)`](cfurlcopyresourcespecifier(__)~d517ec.md) — Returns any additional resource specifiers after the path.
- [`CFURLCopyScheme(_:)`](cfurlcopyscheme(__)~7b9e2f.md) — Returns the scheme portion of a given URL.
- [`CFURLCopyStrictPath(_:_:)`](cfurlcopystrictpath(____)~97f796.md) — Returns the path portion of a given URL.
- [`CFURLCopyUserName(_:)`](cfurlcopyusername(__)~61d27d.md) — Returns the user name from a given URL.
- [`CFURLGetPortNumber(_:)`](cfurlgetportnumber(__)~bd0a1e.md) — Returns the port number from a given URL.
