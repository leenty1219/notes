---
title: "HKQuantityTypeIdentifier"
path: /documentation/healthkit/hkquantitytypeidentifier
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier
kind: struct
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKQuantityTypeIdentifier

*Structure*

The identifiers that create quantity type objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
struct HKQuantityTypeIdentifier
```

## Overview

To create an [`HKQuantityType`](hkquantitytype.md) instance, pass an [`HKQuantityTypeIdentifier`](hkquantitytypeidentifier.md) value to the [`quantityType(forIdentifier:)`](hkobjecttype/quantitytype(foridentifier_)~fc1bb2.md) method.

## Topics

### Activity

- [`stepCount`](hkquantitytypeidentifier/stepcount.md) — A quantity sample type that measures the number of steps the user has taken.
- [`distanceWalkingRunning`](hkquantitytypeidentifier/distancewalkingrunning.md) — A quantity sample type that measures the distance the user has moved by walking or running.
- [`runningGroundContactTime`](hkquantitytypeidentifier/runninggroundcontacttime.md) — A quantity sample type that measures the amount of time the runner’s foot is in contact with the ground while running.
- [`runningPower`](hkquantitytypeidentifier/runningpower.md) — A quantity sample type that measures the rate of work required for the runner to maintain their speed.
- [`runningSpeed`](hkquantitytypeidentifier/runningspeed.md) — A quantity sample type that measures the runner’s speed.
- [`runningStrideLength`](hkquantitytypeidentifier/runningstridelength.md) — A quantity sample type that measures the distance covered by a single step while running.
- [`runningVerticalOscillation`](hkquantitytypeidentifier/runningverticaloscillation.md) — A quantity sample type measuring pelvis vertical range of motion during a single running stride.
- [`distanceCycling`](hkquantitytypeidentifier/distancecycling.md) — A quantity sample type that measures the distance the user has moved by cycling.
- [`pushCount`](hkquantitytypeidentifier/pushcount.md) — A quantity sample type that measures the number of pushes that the user has performed while using a wheelchair.
- [`distanceWheelchair`](hkquantitytypeidentifier/distancewheelchair.md) — A quantity sample type that measures the distance the user has moved using a wheelchair.
- [`swimmingStrokeCount`](hkquantitytypeidentifier/swimmingstrokecount.md) — A quantity sample type that measures the number of strokes performed while swimming.
- [`distanceSwimming`](hkquantitytypeidentifier/distanceswimming.md) — A quantity sample type that measures the distance the user has moved while swimming.
- [`distanceDownhillSnowSports`](hkquantitytypeidentifier/distancedownhillsnowsports.md) — A quantity sample type that measures the distance the user has traveled while skiing or snowboarding.
- [`basalEnergyBurned`](hkquantitytypeidentifier/basalenergyburned.md) — A quantity sample type that measures the resting energy burned by the user.
- [`activeEnergyBurned`](hkquantitytypeidentifier/activeenergyburned.md) — A quantity sample type that measures the amount of active energy the user has burned.
- [`flightsClimbed`](hkquantitytypeidentifier/flightsclimbed.md) — A quantity sample type that measures the number flights of stairs that the user has climbed.
- [`nikeFuel`](hkquantitytypeidentifier/nikefuel.md) — A quantity sample type that measures the number of NikeFuel points the user has earned.
- [`appleExerciseTime`](hkquantitytypeidentifier/appleexercisetime.md) — A quantity sample type that measures the amount of time the user spent exercising.
- [`appleMoveTime`](hkquantitytypeidentifier/applemovetime.md) — A quantity sample type that measures the amount of time the user has spent performing activities that involve full-body movements during the specified day.
- [`appleStandTime`](hkquantitytypeidentifier/applestandtime.md) — A quantity sample type that measures the amount of time the user has spent standing.
- [`vo2Max`](hkquantitytypeidentifier/vo2max.md) — A quantity sample that measures the maximal oxygen consumption during exercise.
- [`crossCountrySkiingSpeed`](hkquantitytypeidentifier/crosscountryskiingspeed.md) — A quantity sample type that measures how fast you are traveling while cross country skiing.
- [`cyclingCadence`](hkquantitytypeidentifier/cyclingcadence.md) — A quantity sample type that represents the rate at which the user is pedaling.
- [`cyclingFunctionalThresholdPower`](hkquantitytypeidentifier/cyclingfunctionalthresholdpower.md) — A quantity sample type that measures the estimated maximum average power sustained while riding a bike for 60 minutes.
- [`cyclingPower`](hkquantitytypeidentifier/cyclingpower.md) — A quantity sample type that measures the estimated power being used while riding a bike.
- [`cyclingSpeed`](hkquantitytypeidentifier/cyclingspeed.md) — A quantity sample type that measures how fast you are traveling while riding a bike.
- [`distanceCrossCountrySkiing`](hkquantitytypeidentifier/distancecrosscountryskiing.md) — A quantity sample type that measures the distance the user has moved by cross country skiing.
- [`distancePaddleSports`](hkquantitytypeidentifier/distancepaddlesports.md) — A quantity sample type that measures the distance the user has moved by paddling sports.
- [`distanceRowing`](hkquantitytypeidentifier/distancerowing.md) — A quantity sample type that measures the distance the user has moved by rowing.
- [`distanceSkatingSports`](hkquantitytypeidentifier/distanceskatingsports.md) — A quantity sample type that measures the distance the user has moved by skating.
- [`estimatedWorkoutEffortScore`](hkquantitytypeidentifier/estimatedworkouteffortscore.md)
- [`paddleSportsSpeed`](hkquantitytypeidentifier/paddlesportsspeed.md) — A quantity sample type that measures the distance the user has moved by paddling sports.
- [`physicalEffort`](hkquantitytypeidentifier/physicaleffort.md) — A quantity sample type that measures the estimated amount of energy being used to perform a task excluding other factors such as temperature, altitude, or heart rate.
- [`rowingSpeed`](hkquantitytypeidentifier/rowingspeed.md) — A quantity sample type that measures how fast the rower is moving.
- [`workoutEffortScore`](hkquantitytypeidentifier/workouteffortscore.md)

### Body measurements

- [`height`](hkquantitytypeidentifier/height.md) — A quantity sample type that measures the user’s height.
- [`bodyMass`](hkquantitytypeidentifier/bodymass.md) — A quantity sample type that measures the user’s weight.
- [`bodyMassIndex`](hkquantitytypeidentifier/bodymassindex.md) — A quantity sample type that measures the user’s body mass index.
- [`leanBodyMass`](hkquantitytypeidentifier/leanbodymass.md) — A quantity sample type that measures the user’s lean body mass.
- [`bodyFatPercentage`](hkquantitytypeidentifier/bodyfatpercentage.md) — A quantity sample type that measures the user’s body fat percentage.
- [`waistCircumference`](hkquantitytypeidentifier/waistcircumference.md) — A quantity sample type that measures the user’s waist circumference.
- [`appleSleepingWristTemperature`](hkquantitytypeidentifier/applesleepingwristtemperature.md) — A quantity sample type that records the wrist temperature during sleep.

### Reproductive health

- [`basalBodyTemperature`](hkquantitytypeidentifier/basalbodytemperature.md) — A quantity sample type that records the user’s basal body temperature.

### Hearing

- [`environmentalAudioExposure`](hkquantitytypeidentifier/environmentalaudioexposure.md) — A quantity sample type that measures audio exposure to sounds in the environment.
- [`environmentalSoundReduction`](hkquantitytypeidentifier/environmentalsoundreduction.md) — A quantity sample type that measures the difference in sound intensity when wearing headphones that lower environmental sound levels.
- [`headphoneAudioExposure`](hkquantitytypeidentifier/headphoneaudioexposure.md) — A quantity sample type that measures audio exposure from headphones.

### Vital signs

- [`heartRate`](hkquantitytypeidentifier/heartrate.md) — A quantity sample type that measures the user’s heart rate.
- [`restingHeartRate`](hkquantitytypeidentifier/restingheartrate.md) — A quantity sample type that measures the user’s resting heart rate.
- [`walkingHeartRateAverage`](hkquantitytypeidentifier/walkingheartrateaverage.md) — A quantity sample type that measures the user’s heart rate while walking.
- [`heartRateVariabilitySDNN`](hkquantitytypeidentifier/heartratevariabilitysdnn.md) — A quantity sample type that measures the standard deviation of heartbeat intervals.
- [`heartRateRecoveryOneMinute`](hkquantitytypeidentifier/heartraterecoveryoneminute.md) — A quantity sample that records the reduction in heart rate from the peak exercise rate to the rate one minute after exercising ended.
- [`atrialFibrillationBurden`](hkquantitytypeidentifier/atrialfibrillationburden.md) — A quantity type that measures an estimate of the percentage of time a person’s heart shows signs of atrial fibrillation (AFib) while wearing Apple Watch.
- [`oxygenSaturation`](hkquantitytypeidentifier/oxygensaturation.md) — A quantity sample type that measures the user’s oxygen saturation.
- [`bodyTemperature`](hkquantitytypeidentifier/bodytemperature.md) — A quantity sample type that measures the user’s body temperature.
- [`bloodPressureDiastolic`](hkquantitytypeidentifier/bloodpressurediastolic.md) — A quantity sample type that measures the user’s diastolic blood pressure.
- [`bloodPressureSystolic`](hkquantitytypeidentifier/bloodpressuresystolic.md) — A quantity sample type that measures the user’s systolic blood pressure.
- [`respiratoryRate`](hkquantitytypeidentifier/respiratoryrate.md) — A quantity sample type that measures the user’s respiratory rate.

### Lab and test results

- [`bloodGlucose`](hkquantitytypeidentifier/bloodglucose.md) — A quantity sample type that measures the user’s blood glucose level.
- [`electrodermalActivity`](hkquantitytypeidentifier/electrodermalactivity.md) — A quantity sample type that measures electrodermal activity.
- [`forcedExpiratoryVolume1`](hkquantitytypeidentifier/forcedexpiratoryvolume1.md) — A quantity sample type that measures the amount of air that can be forcibly exhaled from the lungs during the first second of a forced exhalation.
- [`forcedVitalCapacity`](hkquantitytypeidentifier/forcedvitalcapacity.md) — A quantity sample type that measures the amount of air that can be forcibly exhaled from the lungs after taking the deepest breath possible.
- [`inhalerUsage`](hkquantitytypeidentifier/inhalerusage.md) — A quantity sample type that measures the number of puffs the user takes from their inhaler.
- [`insulinDelivery`](hkquantitytypeidentifier/insulindelivery.md) — A quantity sample that measures the amount of insulin delivered.
- [`numberOfTimesFallen`](hkquantitytypeidentifier/numberoftimesfallen.md) — A quantity sample type that measures the number of times the user fell.
- [`peakExpiratoryFlowRate`](hkquantitytypeidentifier/peakexpiratoryflowrate.md) — A quantity sample type that measures the user’s maximum flow rate generated during a forceful exhalation.
- [`peripheralPerfusionIndex`](hkquantitytypeidentifier/peripheralperfusionindex.md) — A quantity sample type that measures the user’s peripheral perfusion index.

### Mindfulness and Sleep

- [`appleSleepingWristTemperature`](hkquantitytypeidentifier/applesleepingwristtemperature.md) — A quantity sample type that records the wrist temperature during sleep.
- [`appleSleepingBreathingDisturbances`](hkquantitytypeidentifier/applesleepingbreathingdisturbances.md)

### Nutrition

- [`dietaryBiotin`](hkquantitytypeidentifier/dietarybiotin.md) — A quantity sample type that measures the amount of biotin (vitamin B7) consumed.
- [`dietaryCaffeine`](hkquantitytypeidentifier/dietarycaffeine.md) — A quantity sample type that measures the amount of caffeine consumed.
- [`dietaryCalcium`](hkquantitytypeidentifier/dietarycalcium.md) — A quantity sample type that measures the amount of calcium consumed.
- [`dietaryCarbohydrates`](hkquantitytypeidentifier/dietarycarbohydrates.md) — A quantity sample type that measures the amount of carbohydrates consumed.
- [`dietaryChloride`](hkquantitytypeidentifier/dietarychloride.md) — A quantity sample type that measures the amount of chloride consumed.
- [`dietaryCholesterol`](hkquantitytypeidentifier/dietarycholesterol.md) — A quantity sample type that measures the amount of cholesterol consumed.
- [`dietaryChromium`](hkquantitytypeidentifier/dietarychromium.md) — A quantity sample type that measures the amount of chromium consumed.
- [`dietaryCopper`](hkquantitytypeidentifier/dietarycopper.md) — A quantity sample type that measures the amount of copper consumed.
- [`dietaryEnergyConsumed`](hkquantitytypeidentifier/dietaryenergyconsumed.md) — A quantity sample type that measures the amount of energy consumed.
- [`dietaryFatMonounsaturated`](hkquantitytypeidentifier/dietaryfatmonounsaturated.md) — A quantity sample type that measures the amount of monounsaturated fat consumed.
- [`dietaryFatPolyunsaturated`](hkquantitytypeidentifier/dietaryfatpolyunsaturated.md) — A quantity sample type that measures the amount of polyunsaturated fat consumed.
- [`dietaryFatSaturated`](hkquantitytypeidentifier/dietaryfatsaturated.md) — A quantity sample type that measures the amount of saturated fat consumed.
- [`dietaryFatTotal`](hkquantitytypeidentifier/dietaryfattotal.md) — A quantity sample type that measures the total amount of fat consumed.
- [`dietaryFiber`](hkquantitytypeidentifier/dietaryfiber.md) — A quantity sample type that measures the amount of fiber consumed.
- [`dietaryFolate`](hkquantitytypeidentifier/dietaryfolate.md) — A quantity sample type that measures the amount of folate (folic acid) consumed.
- [`dietaryIodine`](hkquantitytypeidentifier/dietaryiodine.md) — A quantity sample type that measures the amount of iodine consumed.
- [`dietaryIron`](hkquantitytypeidentifier/dietaryiron.md) — A quantity sample type that measures the amount of iron consumed.
- [`dietaryMagnesium`](hkquantitytypeidentifier/dietarymagnesium.md) — A quantity sample type that measures the amount of magnesium consumed.
- [`dietaryManganese`](hkquantitytypeidentifier/dietarymanganese.md) — A quantity sample type that measures the amount of manganese consumed.
- [`dietaryMolybdenum`](hkquantitytypeidentifier/dietarymolybdenum.md) — A quantity sample type that measures the amount of molybdenum consumed.
- [`dietaryNiacin`](hkquantitytypeidentifier/dietaryniacin.md) — A quantity sample type that measures the amount of niacin (vitamin B3) consumed.
- [`dietaryPantothenicAcid`](hkquantitytypeidentifier/dietarypantothenicacid.md) — A quantity sample type that measures the amount of pantothenic acid (vitamin B5) consumed.
- [`dietaryPhosphorus`](hkquantitytypeidentifier/dietaryphosphorus.md) — A quantity sample type that measures the amount of phosphorus consumed.
- [`dietaryPotassium`](hkquantitytypeidentifier/dietarypotassium.md) — A quantity sample type that measures the amount of potassium consumed.
- [`dietaryProtein`](hkquantitytypeidentifier/dietaryprotein.md) — A quantity sample type that measures the amount of protein consumed.
- [`dietaryRiboflavin`](hkquantitytypeidentifier/dietaryriboflavin.md) — A quantity sample type that measures the amount of riboflavin (vitamin B2) consumed.
- [`dietarySelenium`](hkquantitytypeidentifier/dietaryselenium.md) — A quantity sample type that measures the amount of selenium consumed.
- [`dietarySodium`](hkquantitytypeidentifier/dietarysodium.md) — A quantity sample type that measures the amount of sodium consumed.
- [`dietarySugar`](hkquantitytypeidentifier/dietarysugar.md) — A quantity sample type that measures the amount of sugar consumed.
- [`dietaryThiamin`](hkquantitytypeidentifier/dietarythiamin.md) — A quantity sample type that measures the amount of thiamin (vitamin B1) consumed.
- [`dietaryVitaminA`](hkquantitytypeidentifier/dietaryvitamina.md) — A quantity sample type that measures the amount of vitamin A consumed.
- [`dietaryVitaminB12`](hkquantitytypeidentifier/dietaryvitaminb12.md) — A quantity sample type that measures the amount of cyanocobalamin (vitamin B12) consumed.
- [`dietaryVitaminB6`](hkquantitytypeidentifier/dietaryvitaminb6.md) — A quantity sample type that measures the amount of pyridoxine (vitamin B6) consumed.
- [`dietaryVitaminC`](hkquantitytypeidentifier/dietaryvitaminc.md) — A quantity sample type that measures the amount of vitamin C consumed.
- [`dietaryVitaminD`](hkquantitytypeidentifier/dietaryvitamind.md) — A quantity sample type that measures the amount of vitamin D consumed.
- [`dietaryVitaminE`](hkquantitytypeidentifier/dietaryvitamine.md) — A quantity sample type that measures the amount of vitamin E consumed.
- [`dietaryVitaminK`](hkquantitytypeidentifier/dietaryvitamink.md) — A quantity sample type that measures the amount of vitamin K consumed.
- [`dietaryWater`](hkquantitytypeidentifier/dietarywater.md) — A quantity sample type that measures the amount of water consumed.
- [`dietaryZinc`](hkquantitytypeidentifier/dietaryzinc.md) — A quantity sample type that measures the amount of zinc consumed.

### Alcohol consumption

- [`bloodAlcoholContent`](hkquantitytypeidentifier/bloodalcoholcontent.md) — A quantity sample type that measures the user’s blood alcohol content.
- [`numberOfAlcoholicBeverages`](hkquantitytypeidentifier/numberofalcoholicbeverages.md) — A quantity sample type that measures the number of standard alcoholic drinks that the user has consumed.

### Mobility

- [`appleWalkingSteadiness`](hkquantitytypeidentifier/applewalkingsteadiness.md) — A quantity sample type that measures the steadiness of the user’s gait.
- [`sixMinuteWalkTestDistance`](hkquantitytypeidentifier/sixminutewalktestdistance.md) — A quantity sample type that stores the distance a user can walk during a six-minute walk test.
- [`walkingSpeed`](hkquantitytypeidentifier/walkingspeed.md) — A quantity sample type that measures the user’s average speed when walking steadily over flat ground.
- [`walkingStepLength`](hkquantitytypeidentifier/walkingsteplength.md) — A quantity sample type that measures the average length of the user’s step when walking steadily over flat ground.
- [`walkingAsymmetryPercentage`](hkquantitytypeidentifier/walkingasymmetrypercentage.md) — A quantity sample type that measures the percentage of steps in which one foot moves at a different speed than the other when walking on flat ground.
- [`walkingDoubleSupportPercentage`](hkquantitytypeidentifier/walkingdoublesupportpercentage.md) — A quantity sample type that measures the percentage of time when both of the user’s feet touch the ground while walking steadily over flat ground.
- [`stairAscentSpeed`](hkquantitytypeidentifier/stairascentspeed.md) — A quantity sample type measuring the user’s speed while climbing a flight of stairs.
- [`stairDescentSpeed`](hkquantitytypeidentifier/stairdescentspeed.md) — A quantity sample type measuring the user’s speed while descending a flight of stairs.

### UV exposure

- [`timeInDaylight`](hkquantitytypeidentifier/timeindaylight.md) — A quantity sample type that measures amount of time the user spent in daylight.
- [`uvExposure`](hkquantitytypeidentifier/uvexposure.md) — A quantity sample type that measures the user’s exposure to UV radiation.

### Diving

- [`underwaterDepth`](hkquantitytypeidentifier/underwaterdepth.md) — A quantity sample that records a person’s depth underwater.
- [`waterTemperature`](hkquantitytypeidentifier/watertemperature.md) — A quantity sample that records the water temperature.

### Initializers

- [`init(rawValue:)`](hkquantitytypeidentifier/init(rawvalue_)~856649.md) — Returns a newly initialized quantity type identifier using the provided string.

### Type Properties

- [`heartRateVariabilityRMSSD`](hkquantitytypeidentifier/heartratevariabilityrmssd.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating quantity types

- [`quantityType(forIdentifier:)`](hkobjecttype/quantitytype(foridentifier_)~fc1bb2.md) — Returns the shared quantity type for the provided identifier.
