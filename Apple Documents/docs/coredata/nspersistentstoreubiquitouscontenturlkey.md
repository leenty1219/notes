---
title: "NSPersistentStoreUbiquitousContentURLKey"
path: /documentation/coredata/nspersistentstoreubiquitouscontenturlkey
url: https://developer.apple.com/documentation/coredata/nspersistentstoreubiquitouscontenturlkey
kind: var
module: Core Data
platforms: "iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)"
---

# NSPersistentStoreUbiquitousContentURLKey

*Global Variable*

Option to specify the log path to use for ubiquitous content logs.

**Availability:** iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)

```swift
let NSPersistentStoreUbiquitousContentURLKey: String
```

## Discussion

In iOS 6 and OS X 10.8 and below, this option is required for ubiquitous content to function. In iOS 7 and macOS 10.9 and later, it is optional.

## See Also

### Deprecated

- [`NSExternalRecordsDirectoryOption`](nsexternalrecordsdirectoryoption.md) — Option indicating the directory where Spotlight external record files should be written to. *(deprecated)*
- [`NSExternalRecordExtensionOption`](nsexternalrecordextensionoption.md) — Option indicating the file extension to use for Spotlight external record files. *(deprecated)*
- [`NSExternalRecordsFileFormatOption`](nsexternalrecordsfileformatoption.md) — Option to specify the file format of a Spotlight external records. *(deprecated)*
- [`NSPersistentStoreUbiquitousContentNameKey`](nspersistentstoreubiquitouscontentnamekey.md) — Option to specify that a persistent store has a given name in ubiquity. *(deprecated)*
- [`NSPersistentStoreUbiquitousPeerTokenOption`](nspersistentstoreubiquitouspeertokenoption.md) — The corresponding value is an optionally specified string which will be mixed in to Core Data’s identifier for each iCloud peer. The value must be an alphanumeric string without any special characters, whitespace or punctuation. The prim... *(deprecated)*
- [`NSPersistentStoreRemoveUbiquitousMetadataOption`](nspersistentstoreremoveubiquitousmetadataoption.md) — The corresponding value is an `NSNumber` object representing a boolean that indicates whether the receiver should remove all associated ubiquity metadata from a persistent store. You typically use this option during migration or copying ... *(deprecated)*
- [`NSPersistentStoreUbiquitousContainerIdentifierKey`](nspersistentstoreubiquitouscontaineridentifierkey.md) — The a string specifying the iCloud container identifier. *(deprecated)*
- [`NSPersistentStoreRebuildFromUbiquitousContentOption`](nspersistentstorerebuildfromubiquitouscontentoption.md) — The corresponding value is an `NSNumber` object representing a boolean that indicates whether the receiver should erase the local store file and rebuild it from the iCloud data in Mobile Documents. *(deprecated)*
