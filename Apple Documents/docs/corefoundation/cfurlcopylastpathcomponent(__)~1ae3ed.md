---
title: "CFURLCopyLastPathComponent(_:)"
path: /documentation/corefoundation/cfurlcopylastpathcomponent(_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcopylastpathcomponent(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURLCopyLastPathComponent(_:)

*Function*

Returns the last path component of a given URL.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFURLCopyLastPathComponent(_ url: CFURL!) -> CFString!
```

## Parameters

- `url`: The `CFURL` object to examine.

## Return Value

The last path component of `url`. Ownership follows the create rule. See [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Note that if there is no last path component, this function returns an empty string. In the code sample shown, `lastPathComponent` is an empty string.

```objc
CFStringRef urlString = CFSTR("http://www.apple.com");
CFURLRef url = CFURLCreateWithString(NULL, urlString, NULL);
CFStringRef lastPathComponent = CFURLCopyLastPathComponent (url);
```

If `urlString` were created with `CFSTR("http://www.apple.com/")`, then `lastPathComponent` would be a `CFString` object containing the character “`/`”.

See also [`CFURLCopyPathExtension(_:)`](cfurlcopypathextension(__)~6daeb1.md).

## See Also

### Accessing the Parts of a URL

- [`CFURLCanBeDecomposed(_:)`](cfurlcanbedecomposed(__)~b1becf.md) — Determines if the given URL conforms to RFC 1808 and therefore can be decomposed.
- [`CFURLCopyFileSystemPath(_:_:)`](cfurlcopyfilesystempath(____)~530625.md) — Returns the path portion of a given URL.
- [`CFURLCopyFragment(_:_:)`](cfurlcopyfragment(____)~1a6366.md) — Returns the fragment from a given URL.
- [`CFURLCopyHostName(_:)`](cfurlcopyhostname(__)~07be1d.md) — Returns the host name of a given URL.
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
