---
title: "lookupInfos(with:)"
path: /documentation/cloudkit/ckuseridentity/lookupinfo-swift.class/lookupinfos(with:)
url: https://developer.apple.com/documentation/cloudkit/ckuseridentity/lookupinfo-swift.class/lookupinfos(with:)
kind: method
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# lookupInfos(with:)

*Type Method*

Returns an array of lookup infos for the specified user record IDs.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class func lookupInfos(with recordIDs: [CKRecord.ID]) -> [CKUserIdentity.LookupInfo]
```

## Parameters

- `recordIDs`: The user record IDs for looking up the user identities.

## Discussion

Use the values that this method returns in an [`CKDiscoverUserIdentitiesOperation`](../../ckdiscoveruseridentitiesoperation.md) operation or an  [`CKFetchShareParticipantsOperation`](../../ckfetchshareparticipantsoperation.md) operation to retrieve the corresponding user identities.

## See Also

### Creating Multiple Lookup Infos

- [`lookupInfos(withEmails:)`](lookupinfos(withemails_)~89a25f.md) — Returns an array of lookup infos for the specified email addresses.
- [`lookupInfos(withPhoneNumbers:)`](lookupinfos(withphonenumbers_)~1e0d84.md) — Returns an array of lookup infos for the specified phone numbers.
