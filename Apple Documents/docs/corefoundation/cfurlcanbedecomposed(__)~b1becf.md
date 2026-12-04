---
title: "CFURLCanBeDecomposed(_:)"
path: /documentation/corefoundation/cfurlcanbedecomposed(_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcanbedecomposed(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLCanBeDecomposed(_:)

*Function*

Determines if the given URL conforms to RFC 1808 and therefore can be decomposed.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLCanBeDecomposed(_ anURL: CFURL!) -> Bool
```

## Parameters

- `anURL`: The `CFURL` object to test.

## Return Value

`true` if `anURL` conforms to RFC 1808, `false` otherwise.

## Discussion

If a `CFURL` object can be decomposed, you can retrieve separately each of the four components (scheme, net location, path, and resource specifier), as well as the base URL.

Relative URLs are permitted to have only paths (or a variety of other configurations); these are considered decomposable if their base URL is decomposable. If no base URL is present, they are considered decomposable.

## See Also

### Accessing the Parts of a URL

- [`CFURLCopyFileSystemPath(_:_:)`](cfurlcopyfilesystempath(____)~530625.md) — Returns the path portion of a given URL.
- [`CFURLCopyFragment(_:_:)`](cfurlcopyfragment(____)~1a6366.md) — Returns the fragment from a given URL.
- [`CFURLCopyHostName(_:)`](cfurlcopyhostname(__)~07be1d.md) — Returns the host name of a given URL.
- [`CFURLCopyLastPathComponent(_:)`](cfurlcopylastpathcomponent(__)~1ae3ed.md) — Returns the last path component of a given URL.
- [`CFURLCopyNetLocation(_:)`](cfurlcopynetlocation(__)~2b5cd9.md) — Returns the net location portion of a given URL.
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
