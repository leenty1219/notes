---
title: "CNErrorUserInfoValidationErrorsKey"
path: /documentation/contacts/cnerroruserinfovalidationerrorskey
url: https://developer.apple.com/documentation/contacts/cnerroruserinfovalidationerrorskey
kind: var
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNErrorUserInfoValidationErrorsKey

*Global Variable*

An array of validation-related error objects.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
let CNErrorUserInfoValidationErrorsKey: String
```

## Discussion

An array of [`NSError`](../foundation/nserror.md) objects for [`CNError.Code.validationMultipleErrors`](cnerror/code/validationmultipleerrors.md).

## See Also

### Error data keys

- [`CNErrorUserInfoAffectedRecordsKey`](cnerroruserinfoaffectedrecordskey.md) — The contact, group, and container objects for which the error code applies.
- [`CNErrorUserInfoAffectedRecordIdentifiersKey`](cnerroruserinfoaffectedrecordidentifierskey.md) — String objects for which the error code applies.
- [`CNErrorUserInfoKeyPathsKey`](cnerroruserinfokeypathskey.md) — An array of key paths associated with a given error.
