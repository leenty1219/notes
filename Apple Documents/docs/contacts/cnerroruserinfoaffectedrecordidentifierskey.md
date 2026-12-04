---
title: "CNErrorUserInfoAffectedRecordIdentifiersKey"
path: /documentation/contacts/cnerroruserinfoaffectedrecordidentifierskey
url: https://developer.apple.com/documentation/contacts/cnerroruserinfoaffectedrecordidentifierskey
kind: var
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNErrorUserInfoAffectedRecordIdentifiersKey

*Global Variable*

String objects for which the error code applies.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
let CNErrorUserInfoAffectedRecordIdentifiersKey: String
```

## Discussion

An array of one or more [`NSString`](../foundation/nsstring.md) objects for which the error code applies.

## See Also

### Error data keys

- [`CNErrorUserInfoAffectedRecordsKey`](cnerroruserinfoaffectedrecordskey.md) — The contact, group, and container objects for which the error code applies.
- [`CNErrorUserInfoValidationErrorsKey`](cnerroruserinfovalidationerrorskey.md) — An array of validation-related error objects.
- [`CNErrorUserInfoKeyPathsKey`](cnerroruserinfokeypathskey.md) — An array of key paths associated with a given error.
