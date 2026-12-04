---
title: "CocoaError"
path: /documentation/foundation/cocoaerror
url: https://developer.apple.com/documentation/foundation/cocoaerror
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CocoaError

*Structure*

Describes errors within the Cocoa error domain.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct CocoaError
```

## Topics

### Structures

- [`CocoaError.Code`](cocoaerror/code.md) — The error code itself.

### Instance Properties

- [`affectedObjects`](cocoaerror/affectedobjects.md)
- [`affectedStores`](cocoaerror/affectedstores.md)
- [`filePath`](cocoaerror/filepath.md) — The file path associated with the error, if any.
- [`isCoderError`](cocoaerror/iscodererror.md)
- [`isExecutableError`](cocoaerror/isexecutableerror.md)
- [`isFileError`](cocoaerror/isfileerror.md)
- [`isFontError`](cocoaerror/isfonterror.md)
- [`isFormattingError`](cocoaerror/isformattingerror.md)
- [`isPropertyListError`](cocoaerror/ispropertylisterror.md)
- [`isServiceError`](cocoaerror/isserviceerror.md)
- [`isSharingServiceError`](cocoaerror/issharingserviceerror.md)
- [`isTextReadWriteError`](cocoaerror/istextreadwriteerror.md)
- [`isUbiquitousFileError`](cocoaerror/isubiquitousfileerror.md)
- [`isUserActivityError`](cocoaerror/isuseractivityerror.md)
- [`isValidationError`](cocoaerror/isvalidationerror.md)
- [`isXPCConnectionError`](cocoaerror/isxpcconnectionerror.md)
- [`persistentStoreSaveConflicts`](cocoaerror/persistentstoresaveconflicts-swift.property.md)
- [`stringEncoding`](cocoaerror/stringencoding.md) — The string encoding associated with this error, if any.
- [`underlying`](cocoaerror/underlying.md) — The underlying error behind this error, if any.
- [`underlyingErrors`](cocoaerror/underlyingerrors.md) — A list of underlying errors, if any. It includes the values of both NSUnderlyingErrorKey and NSMultipleUnderlyingErrorsKey. If there are no underlying errors, returns an empty array.
- [`url`](cocoaerror/url.md) — The URL associated with this error, if any.
- [`validationKey`](cocoaerror/validationkey.md)
- [`validationObject`](cocoaerror/validationobject.md)
- [`validationPredicate`](cocoaerror/validationpredicate.md)
- [`validationValue`](cocoaerror/validationvalue.md)

### Type Properties

- [`ServiceApplicationLaunchFailedError`](cocoaerror/serviceapplicationlaunchfailederror-4hf03.md) *(deprecated)*
- [`ServiceApplicationNotFoundError`](cocoaerror/serviceapplicationnotfounderror-9j679.md) *(deprecated)*
- [`ServiceInvalidPasteboardDataError`](cocoaerror/serviceinvalidpasteboarddataerror-4tjaw.md) *(deprecated)*
- [`ServiceMalformedServiceDictionaryError`](cocoaerror/servicemalformedservicedictionaryerror-5cpn1.md) *(deprecated)*
- [`ServiceMiscellaneousError`](cocoaerror/servicemiscellaneouserror-3ti3r.md) *(deprecated)*
- [`ServiceRequestTimedOutError`](cocoaerror/servicerequesttimedouterror-7kzoa.md) *(deprecated)*
- [`SharingServiceNotConfiguredError`](cocoaerror/sharingservicenotconfigurederror-5lamn.md) *(deprecated)*
- [`TextReadInapplicableDocumentTypeError`](cocoaerror/textreadinapplicabledocumenttypeerror-9o1dx.md) *(deprecated)*
- [`TextWriteInapplicableDocumentTypeError`](cocoaerror/textwriteinapplicabledocumenttypeerror-4aoa6.md) *(deprecated)*
- [`coderInvalidValue`](cocoaerror/coderinvalidvalue.md)
- [`coderReadCorrupt`](cocoaerror/coderreadcorrupt.md)
- [`coderReadCorruptError`](cocoaerror/coderreadcorrupterror.md) *(deprecated)*
- [`coderValueNotFound`](cocoaerror/codervaluenotfound.md)
- [`coderValueNotFoundError`](cocoaerror/codervaluenotfounderror.md) *(deprecated)*
- [`coreData`](cocoaerror/coredata.md)
- [`coreDataError`](cocoaerror/coredataerror.md) *(deprecated)*
- [`entityMigrationPolicy`](cocoaerror/entitymigrationpolicy.md)
- [`entityMigrationPolicyError`](cocoaerror/entitymigrationpolicyerror.md) *(deprecated)*
- [`executableArchitectureMismatch`](cocoaerror/executablearchitecturemismatch.md)
- [`executableArchitectureMismatchError`](cocoaerror/executablearchitecturemismatcherror.md) *(deprecated)*
- [`executableLink`](cocoaerror/executablelink.md)
- [`executableLinkError`](cocoaerror/executablelinkerror.md) *(deprecated)*
- [`executableLoad`](cocoaerror/executableload.md)
- [`executableLoadError`](cocoaerror/executableloaderror.md) *(deprecated)*
- [`executableNotLoadable`](cocoaerror/executablenotloadable.md)
- [`executableNotLoadableError`](cocoaerror/executablenotloadableerror.md) *(deprecated)*
- [`executableRuntimeMismatch`](cocoaerror/executableruntimemismatch.md)
- [`executableRuntimeMismatchError`](cocoaerror/executableruntimemismatcherror.md) *(deprecated)*
- [`externalRecordImport`](cocoaerror/externalrecordimport.md)
- [`externalRecordImportError`](cocoaerror/externalrecordimporterror.md) *(deprecated)*
- [`featureUnsupported`](cocoaerror/featureunsupported.md)
- [`featureUnsupportedError`](cocoaerror/featureunsupportederror.md) *(deprecated)*
- [`fileLocking`](cocoaerror/filelocking.md)
- [`fileLockingError`](cocoaerror/filelockingerror.md) *(deprecated)*
- [`fileManagerUnmountBusy`](cocoaerror/filemanagerunmountbusy.md)
- [`fileManagerUnmountBusyError`](cocoaerror/filemanagerunmountbusyerror.md) *(deprecated)*
- [`fileManagerUnmountUnknown`](cocoaerror/filemanagerunmountunknown.md)
- [`fileManagerUnmountUnknownError`](cocoaerror/filemanagerunmountunknownerror.md) *(deprecated)*
- [`fileNoSuchFile`](cocoaerror/filenosuchfile.md)
- [`fileNoSuchFileError`](cocoaerror/filenosuchfileerror.md) *(deprecated)*
- [`fileReadCorruptFile`](cocoaerror/filereadcorruptfile.md)
- [`fileReadCorruptFileError`](cocoaerror/filereadcorruptfileerror.md) *(deprecated)*
- [`fileReadInapplicableStringEncoding`](cocoaerror/filereadinapplicablestringencoding.md)
- [`fileReadInapplicableStringEncodingError`](cocoaerror/filereadinapplicablestringencodingerror.md) *(deprecated)*
- [`fileReadInvalidFileName`](cocoaerror/filereadinvalidfilename.md)
- [`fileReadInvalidFileNameError`](cocoaerror/filereadinvalidfilenameerror.md) *(deprecated)*
- [`fileReadNoPermission`](cocoaerror/filereadnopermission.md)
- [`fileReadNoPermissionError`](cocoaerror/filereadnopermissionerror.md) *(deprecated)*
- [`fileReadNoSuchFile`](cocoaerror/filereadnosuchfile.md)
- [`fileReadNoSuchFileError`](cocoaerror/filereadnosuchfileerror.md) *(deprecated)*
- [`fileReadTooLarge`](cocoaerror/filereadtoolarge.md)
- [`fileReadTooLargeError`](cocoaerror/filereadtoolargeerror.md) *(deprecated)*
- [`fileReadUnknown`](cocoaerror/filereadunknown.md)
- [`fileReadUnknownError`](cocoaerror/filereadunknownerror.md) *(deprecated)*
- [`fileReadUnknownStringEncoding`](cocoaerror/filereadunknownstringencoding.md)
- [`fileReadUnknownStringEncodingError`](cocoaerror/filereadunknownstringencodingerror.md) *(deprecated)*
- [`fileReadUnsupportedScheme`](cocoaerror/filereadunsupportedscheme.md)
- [`fileReadUnsupportedSchemeError`](cocoaerror/filereadunsupportedschemeerror.md) *(deprecated)*
- [`fileWriteFileExists`](cocoaerror/filewritefileexists.md)
- [`fileWriteFileExistsError`](cocoaerror/filewritefileexistserror.md) *(deprecated)*
- [`fileWriteInapplicableStringEncoding`](cocoaerror/filewriteinapplicablestringencoding.md)
- [`fileWriteInapplicableStringEncodingError`](cocoaerror/filewriteinapplicablestringencodingerror.md) *(deprecated)*
- [`fileWriteInvalidFileName`](cocoaerror/filewriteinvalidfilename.md)
- [`fileWriteInvalidFileNameError`](cocoaerror/filewriteinvalidfilenameerror.md) *(deprecated)*
- [`fileWriteNoPermission`](cocoaerror/filewritenopermission.md)
- [`fileWriteNoPermissionError`](cocoaerror/filewritenopermissionerror.md) *(deprecated)*
- [`fileWriteOutOfSpace`](cocoaerror/filewriteoutofspace.md)
- [`fileWriteOutOfSpaceError`](cocoaerror/filewriteoutofspaceerror.md) *(deprecated)*
- [`fileWriteUnknown`](cocoaerror/filewriteunknown.md)
- [`fileWriteUnknownError`](cocoaerror/filewriteunknownerror.md) *(deprecated)*
- [`fileWriteUnsupportedScheme`](cocoaerror/filewriteunsupportedscheme.md)
- [`fileWriteUnsupportedSchemeError`](cocoaerror/filewriteunsupportedschemeerror.md) *(deprecated)*
- [`fileWriteVolumeReadOnly`](cocoaerror/filewritevolumereadonly.md)
- [`fileWriteVolumeReadOnlyError`](cocoaerror/filewritevolumereadonlyerror.md) *(deprecated)*
- [`fontAssetDownloadError`](cocoaerror/fontassetdownloaderror.md)
- [`formatting`](cocoaerror/formatting.md)
- [`formattingError`](cocoaerror/formattingerror.md) *(deprecated)*
- [`inferredMappingModel`](cocoaerror/inferredmappingmodel.md)
- [`inferredMappingModelError`](cocoaerror/inferredmappingmodelerror.md) *(deprecated)*
- [`keyValueValidation`](cocoaerror/keyvaluevalidation.md)
- [`keyValueValidationError`](cocoaerror/keyvaluevalidationerror.md) *(deprecated)*
- [`managedObjectConstraintMerge`](cocoaerror/managedobjectconstraintmerge.md)
- [`managedObjectConstraintMergeError`](cocoaerror/managedobjectconstraintmergeerror.md) *(deprecated)*
- [`managedObjectContextLocking`](cocoaerror/managedobjectcontextlocking.md)
- [`managedObjectContextLockingError`](cocoaerror/managedobjectcontextlockingerror.md) *(deprecated)*
- [`managedObjectExternalRelationship`](cocoaerror/managedobjectexternalrelationship.md)
- [`managedObjectExternalRelationshipError`](cocoaerror/managedobjectexternalrelationshiperror.md) *(deprecated)*
- [`managedObjectMerge`](cocoaerror/managedobjectmerge.md)
- [`managedObjectMergeError`](cocoaerror/managedobjectmergeerror.md) *(deprecated)*
- [`managedObjectReferentialIntegrity`](cocoaerror/managedobjectreferentialintegrity.md)
- [`managedObjectReferentialIntegrityError`](cocoaerror/managedobjectreferentialintegrityerror.md) *(deprecated)*
- [`managedObjectValidation`](cocoaerror/managedobjectvalidation.md)
- [`managedObjectValidationError`](cocoaerror/managedobjectvalidationerror.md) *(deprecated)*
- [`migration`](cocoaerror/migration.md)
- [`migrationCancelled`](cocoaerror/migrationcancelled.md)
- [`migrationCancelledError`](cocoaerror/migrationcancellederror.md) *(deprecated)*
- [`migrationError`](cocoaerror/migrationerror.md) *(deprecated)*
- [`migrationManagerDestinationStore`](cocoaerror/migrationmanagerdestinationstore.md)
- [`migrationManagerDestinationStoreError`](cocoaerror/migrationmanagerdestinationstoreerror.md) *(deprecated)*
- [`migrationManagerSourceStore`](cocoaerror/migrationmanagersourcestore.md)
- [`migrationManagerSourceStoreError`](cocoaerror/migrationmanagersourcestoreerror.md) *(deprecated)*
- [`migrationMissingMappingModel`](cocoaerror/migrationmissingmappingmodel.md)
- [`migrationMissingMappingModelError`](cocoaerror/migrationmissingmappingmodelerror.md) *(deprecated)*
- [`migrationMissingSourceModel`](cocoaerror/migrationmissingsourcemodel.md)
- [`migrationMissingSourceModelError`](cocoaerror/migrationmissingsourcemodelerror.md) *(deprecated)*
- [`persistentStoreCoordinatorLocking`](cocoaerror/persistentstorecoordinatorlocking.md)
- [`persistentStoreCoordinatorLockingError`](cocoaerror/persistentstorecoordinatorlockingerror.md) *(deprecated)*
- [`persistentStoreIncompatibleSchema`](cocoaerror/persistentstoreincompatibleschema.md)
- [`persistentStoreIncompatibleSchemaError`](cocoaerror/persistentstoreincompatibleschemaerror.md) *(deprecated)*
- [`persistentStoreIncompatibleVersionHash`](cocoaerror/persistentstoreincompatibleversionhash.md)
- [`persistentStoreIncompatibleVersionHashError`](cocoaerror/persistentstoreincompatibleversionhasherror.md) *(deprecated)*
- [`persistentStoreIncompleteSave`](cocoaerror/persistentstoreincompletesave.md)
- [`persistentStoreIncompleteSaveError`](cocoaerror/persistentstoreincompletesaveerror.md) *(deprecated)*
- [`persistentStoreInvalidType`](cocoaerror/persistentstoreinvalidtype.md)
- [`persistentStoreInvalidTypeError`](cocoaerror/persistentstoreinvalidtypeerror.md) *(deprecated)*
- [`persistentStoreOpen`](cocoaerror/persistentstoreopen.md)
- [`persistentStoreOpenError`](cocoaerror/persistentstoreopenerror.md) *(deprecated)*
- [`persistentStoreOperation`](cocoaerror/persistentstoreoperation.md)
- [`persistentStoreOperationError`](cocoaerror/persistentstoreoperationerror.md) *(deprecated)*
- [`persistentStoreSave`](cocoaerror/persistentstoresave.md)
- [`persistentStoreSaveConflicts`](cocoaerror/persistentstoresaveconflicts-swift.type.property.md)
- [`persistentStoreSaveConflictsError`](cocoaerror/persistentstoresaveconflictserror.md) *(deprecated)*
- [`persistentStoreSaveError`](cocoaerror/persistentstoresaveerror.md) *(deprecated)*
- [`persistentStoreTimeout`](cocoaerror/persistentstoretimeout.md)
- [`persistentStoreTimeoutError`](cocoaerror/persistentstoretimeouterror.md) *(deprecated)*
- [`persistentStoreTypeMismatch`](cocoaerror/persistentstoretypemismatch.md)
- [`persistentStoreTypeMismatchError`](cocoaerror/persistentstoretypemismatcherror.md) *(deprecated)*
- [`persistentStoreUnsupportedRequestType`](cocoaerror/persistentstoreunsupportedrequesttype.md)
- [`persistentStoreUnsupportedRequestTypeError`](cocoaerror/persistentstoreunsupportedrequesttypeerror.md) *(deprecated)*
- [`propertyListReadCorrupt`](cocoaerror/propertylistreadcorrupt.md)
- [`propertyListReadCorruptError`](cocoaerror/propertylistreadcorrupterror.md) *(deprecated)*
- [`propertyListReadStream`](cocoaerror/propertylistreadstream.md)
- [`propertyListReadStreamError`](cocoaerror/propertylistreadstreamerror.md) *(deprecated)*
- [`propertyListReadUnknownVersion`](cocoaerror/propertylistreadunknownversion.md)
- [`propertyListReadUnknownVersionError`](cocoaerror/propertylistreadunknownversionerror.md) *(deprecated)*
- [`propertyListWriteInvalid`](cocoaerror/propertylistwriteinvalid.md)
- [`propertyListWriteInvalidError`](cocoaerror/propertylistwriteinvaliderror.md) *(deprecated)*
- [`propertyListWriteStream`](cocoaerror/propertylistwritestream.md)
- [`propertyListWriteStreamError`](cocoaerror/propertylistwritestreamerror.md) *(deprecated)*
- [`serviceApplicationLaunchFailed`](cocoaerror/serviceapplicationlaunchfailed.md)
- [`serviceApplicationLaunchFailedError`](cocoaerror/serviceapplicationlaunchfailederror-44r3b.md) *(deprecated)*
- [`serviceApplicationNotFound`](cocoaerror/serviceapplicationnotfound.md)
- [`serviceApplicationNotFoundError`](cocoaerror/serviceapplicationnotfounderror-2vdab.md) *(deprecated)*
- [`serviceInvalidPasteboardData`](cocoaerror/serviceinvalidpasteboarddata.md)
- [`serviceInvalidPasteboardDataError`](cocoaerror/serviceinvalidpasteboarddataerror-49mrz.md) *(deprecated)*
- [`serviceMalformedServiceDictionary`](cocoaerror/servicemalformedservicedictionary.md)
- [`serviceMalformedServiceDictionaryError`](cocoaerror/servicemalformedservicedictionaryerror-3wvlr.md) *(deprecated)*
- [`serviceMiscellaneous`](cocoaerror/servicemiscellaneous.md)
- [`serviceMiscellaneousError`](cocoaerror/servicemiscellaneouserror-18rwt.md) *(deprecated)*
- [`serviceRequestTimedOut`](cocoaerror/servicerequesttimedout.md)
- [`serviceRequestTimedOutError`](cocoaerror/servicerequesttimedouterror-30ucb.md) *(deprecated)*
- [`sharingServiceNotConfigured`](cocoaerror/sharingservicenotconfigured.md)
- [`sharingServiceNotConfiguredError`](cocoaerror/sharingservicenotconfigurederror-1xm1e.md) *(deprecated)*
- [`sqlite`](cocoaerror/sqlite.md)
- [`sqliteError`](cocoaerror/sqliteerror.md) *(deprecated)*
- [`textReadInapplicableDocumentType`](cocoaerror/textreadinapplicabledocumenttype.md)
- [`textReadInapplicableDocumentTypeError`](cocoaerror/textreadinapplicabledocumenttypeerror-5hv73.md) *(deprecated)*
- [`textWriteInapplicableDocumentType`](cocoaerror/textwriteinapplicabledocumenttype.md)
- [`textWriteInapplicableDocumentTypeError`](cocoaerror/textwriteinapplicabledocumenttypeerror-tfdf.md) *(deprecated)*
- [`ubiquitousFileNotUploadedDueToQuota`](cocoaerror/ubiquitousfilenotuploadedduetoquota.md)
- [`ubiquitousFileNotUploadedDueToQuotaError`](cocoaerror/ubiquitousfilenotuploadedduetoquotaerror.md) *(deprecated)*
- [`ubiquitousFileUbiquityServerNotAvailable`](cocoaerror/ubiquitousfileubiquityservernotavailable.md)
- [`ubiquitousFileUnavailable`](cocoaerror/ubiquitousfileunavailable.md)
- [`ubiquitousFileUnavailableError`](cocoaerror/ubiquitousfileunavailableerror.md) *(deprecated)*
- [`userActivityConnectionUnavailable`](cocoaerror/useractivityconnectionunavailable.md)
- [`userActivityConnectionUnavailableError`](cocoaerror/useractivityconnectionunavailableerror.md) *(deprecated)*
- [`userActivityHandoffFailed`](cocoaerror/useractivityhandofffailed.md)
- [`userActivityHandoffFailedError`](cocoaerror/useractivityhandofffailederror.md) *(deprecated)*
- [`userActivityHandoffUserInfoTooLarge`](cocoaerror/useractivityhandoffuserinfotoolarge.md)
- [`userActivityHandoffUserInfoTooLargeError`](cocoaerror/useractivityhandoffuserinfotoolargeerror.md) *(deprecated)*
- [`userActivityRemoteApplicationTimedOut`](cocoaerror/useractivityremoteapplicationtimedout.md)
- [`userActivityRemoteApplicationTimedOutError`](cocoaerror/useractivityremoteapplicationtimedouterror.md) *(deprecated)*
- [`userCancelled`](cocoaerror/usercancelled.md)
- [`userCancelledError`](cocoaerror/usercancellederror.md) *(deprecated)*
- [`validationDateTooLate`](cocoaerror/validationdatetoolate.md)
- [`validationDateTooLateError`](cocoaerror/validationdatetoolateerror.md) *(deprecated)*
- [`validationDateTooSoon`](cocoaerror/validationdatetoosoon.md)
- [`validationDateTooSoonError`](cocoaerror/validationdatetoosoonerror.md) *(deprecated)*
- [`validationInvalidDate`](cocoaerror/validationinvaliddate.md)
- [`validationInvalidDateError`](cocoaerror/validationinvaliddateerror.md) *(deprecated)*
- [`validationMissingMandatoryProperty`](cocoaerror/validationmissingmandatoryproperty.md)
- [`validationMissingMandatoryPropertyError`](cocoaerror/validationmissingmandatorypropertyerror.md) *(deprecated)*
- [`validationMultipleErrors`](cocoaerror/validationmultipleerrors.md)
- [`validationMultipleErrorsError`](cocoaerror/validationmultipleerrorserror.md) *(deprecated)*
- [`validationNumberTooLarge`](cocoaerror/validationnumbertoolarge.md)
- [`validationNumberTooLargeError`](cocoaerror/validationnumbertoolargeerror.md) *(deprecated)*
- [`validationNumberTooSmall`](cocoaerror/validationnumbertoosmall.md)
- [`validationNumberTooSmallError`](cocoaerror/validationnumbertoosmallerror.md) *(deprecated)*
- [`validationRelationshipDeniedDelete`](cocoaerror/validationrelationshipdenieddelete.md)
- [`validationRelationshipDeniedDeleteError`](cocoaerror/validationrelationshipdenieddeleteerror.md) *(deprecated)*
- [`validationRelationshipExceedsMaximumCount`](cocoaerror/validationrelationshipexceedsmaximumcount.md)
- [`validationRelationshipExceedsMaximumCountError`](cocoaerror/validationrelationshipexceedsmaximumcounterror.md) *(deprecated)*
- [`validationRelationshipLacksMinimumCount`](cocoaerror/validationrelationshiplacksminimumcount.md)
- [`validationRelationshipLacksMinimumCountError`](cocoaerror/validationrelationshiplacksminimumcounterror.md) *(deprecated)*
- [`validationStringPatternMatching`](cocoaerror/validationstringpatternmatching.md)
- [`validationStringPatternMatchingError`](cocoaerror/validationstringpatternmatchingerror.md) *(deprecated)*
- [`validationStringTooLong`](cocoaerror/validationstringtoolong.md)
- [`validationStringTooLongError`](cocoaerror/validationstringtoolongerror.md) *(deprecated)*
- [`validationStringTooShort`](cocoaerror/validationstringtooshort.md)
- [`validationStringTooShortError`](cocoaerror/validationstringtooshorterror.md) *(deprecated)*
- [`xpcConnectionInterrupted`](cocoaerror/xpcconnectioninterrupted.md)
- [`xpcConnectionInvalid`](cocoaerror/xpcconnectioninvalid.md)
- [`xpcConnectionReplyInvalid`](cocoaerror/xpcconnectionreplyinvalid.md)

### Type Methods

- [`error(_:userInfo:url:)`](cocoaerror/error(__userinfo_url_)~6de6be.md)

## Relationships

### Conforms To

- [`CustomNSError`](customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Error Codes

- [`MachError`](macherror.md) — Describes an error in the Mach error domain.
- [`POSIXError`](posixerror.md) — Describes an error in the POSIX error domain.
- [NSError Codes](1448136-nserror-codes.md) — Error codes in the Cocoa error domain.
