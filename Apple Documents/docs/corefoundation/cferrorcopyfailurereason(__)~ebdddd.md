---
title: "CFErrorCopyFailureReason(_:)"
path: /documentation/corefoundation/cferrorcopyfailurereason(_:)
url: https://developer.apple.com/documentation/corefoundation/cferrorcopyfailurereason(_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFErrorCopyFailureReason(_:)

*Function*

Returns a human-presentable failure reason for a given error.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFErrorCopyFailureReason(_ err: CFError!) -> CFString!
```

## Parameters

- `err`: The CFError to examine. If this is not a valid CFError, the behavior is undefined.

## Return Value

A localized, human-presentable failure reason for `err`, or `NULL` if no user-presentable string is available. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The failure reason is a complete sentence which describes why the operation failed. In many cases this will be just the “because” part of the description (but as a complete sentence, which makes localization easier). For example, an error description “Could not save file ‘Letter’ in folder ‘Documents’ because the volume ‘MyDisk’ doesn’t have enough space.” might have a corresponding failure reason, “The volume ‘MyDisk’ doesn’t have enough space.”

By default, this function looks for a value for the [`kCFErrorLocalizedFailureReasonKey`](kcferrorlocalizedfailurereasonkey.md) key in the user info dictionary. Toll-free bridged instances of `NSError` might provide additional behaviors for manufacturing this value.

When you create a CFError, you should try to make sure the return value is human-presentable and localized by providing a value for [`kCFErrorLocalizedFailureReasonKey`](kcferrorlocalizedfailurereasonkey.md) in the user info dictionary.

## See Also

### Getting Information About an Error

- [`CFErrorGetDomain(_:)`](cferrorgetdomain(__)~ac71ad.md) — Returns the error domain for a given CFError.
- [`CFErrorGetCode(_:)`](cferrorgetcode(__)~773087.md) — Returns the error code for a given CFError.
- [`CFErrorCopyUserInfo(_:)`](cferrorcopyuserinfo(__)~5c0417.md) — Returns the user info dictionary for a given CFError.
- [`CFErrorCopyDescription(_:)`](cferrorcopydescription(__)~dd2f6c.md) — Returns a human-presentable description for a given error.
- [`CFErrorCopyRecoverySuggestion(_:)`](cferrorcopyrecoverysuggestion(__)~167f32.md) — Returns a human presentable recovery suggestion for a given error.
