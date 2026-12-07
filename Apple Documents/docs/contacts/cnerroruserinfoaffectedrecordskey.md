---
title: "CNErrorUserInfoAffectedRecordsKey"
path: /documentation/contacts/cnerroruserinfoaffectedrecordskey
url: https://developer.apple.com/documentation/contacts/cnerroruserinfoaffectedrecordskey
kind: var
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNErrorUserInfoAffectedRecordsKey

*Global Variable*

The contact, group, and container objects for which the error code applies.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
let CNErrorUserInfoAffectedRecordsKey: String
```

## Discussion

An array of one or more [`CNContact`](cncontact.md), [`CNGroup`](cngroup.md), or [`CNContainer`](cncontainer.md) objects for which the error code applies.

## See Also

### Error data keys

- [`CNErrorUserInfoAffectedRecordIdentifiersKey`](cnerroruserinfoaffectedrecordidentifierskey.md) — String objects for which the error code applies.
- [`CNErrorUserInfoValidationErrorsKey`](cnerroruserinfovalidationerrorskey.md) — An array of validation-related error objects.
- [`CNErrorUserInfoKeyPathsKey`](cnerroruserinfokeypathskey.md) — An array of key paths associated with a given error.
