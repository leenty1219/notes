---
title: "CFErrorGetCode(_:)"
path: /documentation/corefoundation/cferrorgetcode(_:)
url: https://developer.apple.com/documentation/corefoundation/cferrorgetcode(_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFErrorGetCode(_:)

*Function*

Returns the error code for a given CFError.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFErrorGetCode(_ err: CFError!) -> CFIndex
```

## Parameters

- `err`: The error to examine. If this is not a valid CFError, the behavior is undefined.

## Return Value

The error code of `err`.

## Discussion

Note that this function returns the error code for the specified CFError, not an error return for the current call.

## See Also

### Getting Information About an Error

- [`CFErrorGetDomain(_:)`](cferrorgetdomain(__)~ac71ad.md) — Returns the error domain for a given CFError.
- [`CFErrorCopyUserInfo(_:)`](cferrorcopyuserinfo(__)~5c0417.md) — Returns the user info dictionary for a given CFError.
- [`CFErrorCopyDescription(_:)`](cferrorcopydescription(__)~dd2f6c.md) — Returns a human-presentable description for a given error.
- [`CFErrorCopyFailureReason(_:)`](cferrorcopyfailurereason(__)~ebdddd.md) — Returns a human-presentable failure reason for a given error.
- [`CFErrorCopyRecoverySuggestion(_:)`](cferrorcopyrecoverysuggestion(__)~167f32.md) — Returns a human presentable recovery suggestion for a given error.
