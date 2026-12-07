---
title: "CKErrorUserDidResetEncryptedDataKey"
path: /documentation/cloudkit/ckerroruserdidresetencrypteddatakey
url: https://developer.apple.com/documentation/cloudkit/ckerroruserdidresetencrypteddatakey
kind: var
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# CKErrorUserDidResetEncryptedDataKey

*Global Variable*

The key that determines whether CloudKit deletes a record zone because of a user action.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
let CKErrorUserDidResetEncryptedDataKey: String
```

## Mentioned in

- [Encrypting User Data](encrypting-user-data.md)

## Discussion

An [`NSNumber`](../foundation/nsnumber.md) that represents a Boolean value you use to determine whether a user action causes CloudKit to delete a record zone. CloudKit adds this key to the error’s `userInfo` dictionary when the error code is [`CKError.Code.zoneNotFound`](ckerror/code/zonenotfound.md).

## See Also

### Errors

- [`CKErrorDomain`](ckerrordomain.md) — The error domain for CloudKit errors.
- [`CKError`](ckerror.md) — A type that describes a CloudKit error.
- [`CKError.Code`](ckerror/code.md) — The error codes that CloudKit returns.
- [`CKErrorRetryAfterKey`](ckerrorretryafterkey.md) — The key to retrieve the number of seconds to wait before you retry a request.
- [`CKPartialErrorsByItemIDKey`](ckpartialerrorsbyitemidkey.md) — The key to retrieve partial errors.
- [Record Changed Error Keys](record-changed-error-keys.md) — Constants that represent conflicting records in a save operation.
