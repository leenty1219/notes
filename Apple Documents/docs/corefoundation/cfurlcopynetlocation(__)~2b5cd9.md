---
title: "CFURLCopyNetLocation(_:)"
path: /documentation/corefoundation/cfurlcopynetlocation(_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcopynetlocation(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLCopyNetLocation(_:)

*Function*

Returns the net location portion of a given URL.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLCopyNetLocation(_ anURL: CFURL!) -> CFString!
```

## Parameters

- `anURL`: The `CFURL` object to examine.

## Return Value

The net location of `anURL`, or `NULL` if the URL cannot be decomposed (doesn’t conform to RFC 1808). Ownership follows the create rule. See [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The URL net location is the portion of the URL that identifies the network address of the resource. It includes the optional username and password, as well as the target machine’s IP address or host name.

This function leaves any percent escape sequences intact.

## See Also

### Accessing the Parts of a URL

- [`CFURLCanBeDecomposed(_:)`](cfurlcanbedecomposed(__)~b1becf.md) — Determines if the given URL conforms to RFC 1808 and therefore can be decomposed.
- [`CFURLCopyFileSystemPath(_:_:)`](cfurlcopyfilesystempath(____)~530625.md) — Returns the path portion of a given URL.
- [`CFURLCopyFragment(_:_:)`](cfurlcopyfragment(____)~1a6366.md) — Returns the fragment from a given URL.
- [`CFURLCopyHostName(_:)`](cfurlcopyhostname(__)~07be1d.md) — Returns the host name of a given URL.
- [`CFURLCopyLastPathComponent(_:)`](cfurlcopylastpathcomponent(__)~1ae3ed.md) — Returns the last path component of a given URL.
- [`CFURLCopyParameterString(_:_:)`](cfurlcopyparameterstring(____)~9e31d9.md) — Returns the parameter string from a given URL. *(deprecated)*
- [`CFURLCopyPassword(_:)`](cfurlcopypassword(__)~d52070.md) — Returns the password of a given URL.
- [`CFURLCopyPath(_:)`](cfurlcopypath(__)~1b195a.md) — Returns the path portion of a given URL.
- [`CFURLCopyPathExtension(_:)`](cfurlcopypathextension(__)~6daeb1.md) — Returns the path extension of a given URL.
- [`CFURLCopyQueryString(_:_:)`](cfurlcopyquerystring(____)~3a3737.md) — Returns the query string of a given URL.
- [`CFURLCopyResourceSpecifier(_:)`](cfurlcopyresourcespecifier(__)~d517ec.md) — Returns any additional resource specifiers after the path.
- [`CFURLCopyScheme(_:)`](cfurlcopyscheme(__)~7b9e2f.md) — Returns the scheme portion of a given URL.
- [`CFURLCopyStrictPath(_:_:)`](cfurlcopystrictpath(____)~97f796.md) — Returns the path portion of a given URL.
- [`CFURLCopyUserName(_:)`](cfurlcopyusername(__)~61d27d.md) — Returns the user name from a given URL.
- [`CFURLGetPortNumber(_:)`](cfurlgetportnumber(__)~bd0a1e.md) — Returns the port number from a given URL.
