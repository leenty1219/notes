---
title: "Predicate format strings"
path: /documentation/healthkit/predicate-format-strings
url: https://developer.apple.com/documentation/healthkit/predicate-format-strings
kind: collectionGroup
module: HealthKit
---

# Predicate format strings

*API Collection*

Formatting strings for creating predicates.

## Topics

### Object keys

- [`HKPredicateKeyPathUUID`](hkpredicatekeypathuuid.md) — The key path for accessing the object’s UUID inside a predicate format string.
- [`HKPredicateKeyPathMetadata`](hkpredicatekeypathmetadata.md) — The key path for accessing the object’s metadata dictionary inside a predicate format string.
- [`HKPredicateKeyPathSum`](hkpredicatekeypathsum.md) — The key path for accessing the sum of a quantity series inside a predicate format string.

### Quantity sample keys

- [`HKPredicateKeyPathQuantity`](hkpredicatekeypathquantity.md) — The key path for accessing the sample’s quantity.

### Category sample keys

- [`HKPredicateKeyPathCategoryValue`](hkpredicatekeypathcategoryvalue.md) — The key path for accessing the category sample’s value.

### Correlation sample keys

- [`HKPredicateKeyPathCorrelation`](hkpredicatekeypathcorrelation.md) — The key path for accessing the object’s correlation inside a predicate format string.

### Device and source keys

- [`HKPredicateKeyPathDevice`](hkpredicatekeypathdevice.md) — The key path for accessing the object’s device inside a predicate format string.
- [`HKPredicateKeyPathSource`](hkpredicatekeypathsource.md) — The key path for accessing the object’s source inside a predicate format string.
- [`HKPredicateKeyPathSourceRevision`](hkpredicatekeypathsourcerevision.md) — The key path for accessing the object’s source revision inside a predicate format string.

### Start and end date keys

- [`HKPredicateKeyPathStartDate`](hkpredicatekeypathstartdate.md) — The key path for accessing the sample’s start date.
- [`HKPredicateKeyPathEndDate`](hkpredicatekeypathenddate.md) — The key path for accessing the sample’s end date.

### Activity summary keys

- [`HKPredicateKeyPathDateComponents`](hkpredicatekeypathdatecomponents.md) — The key path for accessing an activity summary’s date components.

### Document keys

- [`HKPredicateKeyPathCDAAuthorName`](hkpredicatekeypathcdaauthorname.md) — The key path for accessing the author’s name inside a predicate format string.
- [`HKPredicateKeyPathCDACustodianName`](hkpredicatekeypathcdacustodianname.md) — The key path for accessing the custodian’s name inside a predicate format string.
- [`HKPredicateKeyPathCDAPatientName`](hkpredicatekeypathcdapatientname.md) — The key path for accessing the patient’s name inside a predicate format string.
- [`HKPredicateKeyPathCDATitle`](hkpredicatekeypathcdatitle.md) — The key path for accessing the document’s title inside a predicate format string.

### Clinical record keys

- [`HKPredicateKeyPathClinicalRecordFHIRResourceIdentifier`](hkpredicatekeypathclinicalrecordfhirresourceidentifier.md) — The key path for accessing the clinical record’s Fast Healthcare Interoperability Resources (FHIR) identifier.
- [`HKPredicateKeyPathClinicalRecordFHIRResourceType`](hkpredicatekeypathclinicalrecordfhirresourcetype.md) — The key path for accessing the resource type of a Fast Healthcare Interoperability Resources (FHIR) record.

### Workout keys

- [`HKPredicateKeyPathWorkout`](hkpredicatekeypathworkout.md) — The key path for accessing the object’s workout inside a predicate format string.
- [`HKPredicateKeyPathWorkoutType`](hkpredicatekeypathworkouttype.md) — The key path for accessing the workout’s type.
- [`HKPredicateKeyPathWorkoutDuration`](hkpredicatekeypathworkoutduration.md) — The key path for accessing the workout’s duration.
- [`HKPredicateKeyPathWorkoutAverageQuantity`](hkpredicatekeypathworkoutaveragequantity.md) — The key path for accessing workouts with a matching average quantity.
- [`HKPredicateKeyPathWorkoutMaximumQuantity`](hkpredicatekeypathworkoutmaximumquantity.md) — The key path for accessing workouts with a matching maximum quantity.
- [`HKPredicateKeyPathWorkoutMinimumQuantity`](hkpredicatekeypathworkoutminimumquantity.md) — The key path for accessing workouts with a matching minimum quantity.
- [`HKPredicateKeyPathWorkoutSumQuantity`](hkpredicatekeypathworkoutsumquantity.md) — The key path for accessing workouts with a matching sum.
- [`HKPredicateKeyPathWorkoutTotalDistance`](hkpredicatekeypathworkouttotaldistance.md) — The key path for accessing the workout’s total distance. *(deprecated)*
- [`HKPredicateKeyPathWorkoutTotalEnergyBurned`](hkpredicatekeypathworkouttotalenergyburned.md) — The key path for accessing the workout’s total energy burned. *(deprecated)*
- [`HKPredicateKeyPathWorkoutTotalFlightsClimbed`](hkpredicatekeypathworkouttotalflightsclimbed.md) — The key path for accessing the total number of flights of stairs climbed during the workout. *(deprecated)*
- [`HKPredicateKeyPathWorkoutTotalSwimmingStrokeCount`](hkpredicatekeypathworkouttotalswimmingstrokecount.md) — The key path for accessing the number of strokes during a swimming workout. *(deprecated)*

### Workout activity keys

- [`HKPredicateKeyPathWorkoutActivity`](hkpredicatekeypathworkoutactivity.md) — The key path for accessing a specific workout activity.
- [`HKPredicateKeyPathWorkoutActivityType`](hkpredicatekeypathworkoutactivitytype.md) — The key path for accessing activities that match a workout activity type.
- [`HKPredicateKeyPathWorkoutActivityStartDate`](hkpredicatekeypathworkoutactivitystartdate.md) — The key path for accessing activities with a matching start date.
- [`HKPredicateKeyPathWorkoutActivityEndDate`](hkpredicatekeypathworkoutactivityenddate.md) — The key path for accessing activities with a matching end date.
- [`HKPredicateKeyPathWorkoutActivityDuration`](hkpredicatekeypathworkoutactivityduration.md) — The key path for accessing activities with a matching duration.
- [`HKPredicateKeyPathWorkoutActivityAverageQuantity`](hkpredicatekeypathworkoutactivityaveragequantity.md) — The key path for accessing activities with a matching average quantity.
- [`HKPredicateKeyPathWorkoutActivityMaximumQuantity`](hkpredicatekeypathworkoutactivitymaximumquantity.md) — The key path for accessing activities with a matching maximum quantity.
- [`HKPredicateKeyPathWorkoutActivityMinimumQuantity`](hkpredicatekeypathworkoutactivityminimumquantity.md) — The key path for accessing activities with a matching minimum quantity.
- [`HKPredicateKeyPathWorkoutActivitySumQuantity`](hkpredicatekeypathworkoutactivitysumquantity.md) — The key path for accessing activities with a matching sum.
