---
title: "CNErrorUserInfoKeyPathsKey"
path: /documentation/contacts/cnerroruserinfokeypathskey
url: https://developer.apple.com/documentation/contacts/cnerroruserinfokeypathskey
kind: var
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNErrorUserInfoKeyPathsKey

*Global Variable*

An array of key paths associated with a given error.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
let CNErrorUserInfoKeyPathsKey: String
```

## Discussion

For validation errors, this contains key paths to specific object properties.

## See Also

### Error data keys

- [`CNErrorUserInfoAffectedRecordsKey`](cnerroruserinfoaffectedrecordskey.md) — The contact, group, and container objects for which the error code applies.
- [`CNErrorUserInfoAffectedRecordIdentifiersKey`](cnerroruserinfoaffectedrecordidentifierskey.md) — String objects for which the error code applies.
- [`CNErrorUserInfoValidationErrorsKey`](cnerroruserinfovalidationerrorskey.md) — An array of validation-related error objects.
