---
title: "CFErrorCopyUserInfo(_:)"
path: /documentation/corefoundation/cferrorcopyuserinfo(_:)
url: https://developer.apple.com/documentation/corefoundation/cferrorcopyuserinfo(_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFErrorCopyUserInfo(_:)

*Function*

Returns the user info dictionary for a given CFError.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFErrorCopyUserInfo(_ err: CFError!) -> CFDictionary!
```

## Parameters

- `err`: The error to examine. If this is not a valid CFError, the behavior is undefined.

## Return Value

A dictionary containing the same keys and values as in the userInfo dictionary `err` was created with. Returns an empty dictionary if `NULL` was supplied to the create function. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Getting Information About an Error

- [`CFErrorGetDomain(_:)`](cferrorgetdomain(__)~ac71ad.md) — Returns the error domain for a given CFError.
- [`CFErrorGetCode(_:)`](cferrorgetcode(__)~773087.md) — Returns the error code for a given CFError.
- [`CFErrorCopyDescription(_:)`](cferrorcopydescription(__)~dd2f6c.md) — Returns a human-presentable description for a given error.
- [`CFErrorCopyFailureReason(_:)`](cferrorcopyfailurereason(__)~ebdddd.md) — Returns a human-presentable failure reason for a given error.
- [`CFErrorCopyRecoverySuggestion(_:)`](cferrorcopyrecoverysuggestion(__)~167f32.md) — Returns a human presentable recovery suggestion for a given error.
