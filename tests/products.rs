use app::models::{
    Address, AlternativeIdentifier, BatteryChemistry, CellTechnology, CertificationAgency, Checklist, Checksum,
    ChecksumType, CountryCode, DcInput, DcOutput, Dimension, ElectricalEnergyUnit, ElectricalPowerUnit, EntityFields,
    Firmware, HardwareBom, IdentifierType, LengthUnit, Location, Manufacturer, ModuleElectRating,
    ModuleRatingCondition, Mppt, PowerDcPeak, PowerUnit, ProdBattery, ProdCell, ProdCertification, ProdGlazing,
    ProdModule, ProductFields, Question, SourceCountry, StandardType, Tag, TemperatureUnit, Warranty, WarrantyType,
};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_battery_keeps_its_nested_orange_button_data(_app: Application) -> laravel::Result<()> {
    let manufacturer = Manufacturer::factory().create().await?;
    create!(manufacturer.addresses() {
        city: "Golden",
        location: Location { latitude: 39.7555, longitude: -105.2211 },
    })
    .await?;

    let battery = create!(ProdBattery {
        product: (ProductFields {
            prod_name: Some("PowerBlock 13".into()),
            ..ProductFields::default()
        }),
        manufacturer: &manufacturer,
        battery_chemistry_type: BatteryChemistry::LiFePO4,
        energy_capacity_nominal: 13.5,
        energy_capacity_nominal_unit: ElectricalEnergyUnit::KilowattHour,
        energy_capacity_nominal_decimals: 1,
        dimension: Dimension {
            height: 1150.0,
            height_unit: LengthUnit::Millimetre
        },
        warranties: [Warranty {
            warranty_name: "Product",
            warranty_type: WarrantyType::Material
        }],
        alternative_identifiers: [AlternativeIdentifier {
            identifier: "PB-13",
            identifier_type: IdentifierType::ProdCode
        }],
        dc_input: DcInput {
            mppts: [Mppt { mppt_input_strings: 2 }]
        },
        dc_output: DcOutput {
            power_dc_peaks: [PowerDcPeak {
                power_dc: 10.0,
                power_dc_unit: PowerUnit::Kilowatt
            }]
        },
    })
    .await?;

    let battery = ProdBattery::query()
        .with((
            ProdBattery::manufacturer.with(Manufacturer::addresses.with(Address::location)),
            ProdBattery::dimension,
            ProdBattery::warranties,
            ProdBattery::alternative_identifiers,
            ProdBattery::dc_input.with(DcInput::mppts),
            ProdBattery::dc_output.with(DcOutput::power_dc_peaks),
        ))
        .find_or_fail(battery.id)
        .await?;

    assert_eq!(battery.product.prod_name.as_deref(), Some("PowerBlock 13"));
    assert_eq!(battery.battery_chemistry_type, Some(BatteryChemistry::LiFePO4));
    assert_eq!(battery.energy_capacity_nominal, Some(13.5));
    assert_eq!(
        battery.energy_capacity_nominal_unit,
        Some(ElectricalEnergyUnit::KilowattHour)
    );
    assert_eq!(battery.energy_capacity_nominal_decimals, Some(1));

    let manufacturer = battery.manufacturer.as_ref().expect("manufacturer");
    assert_eq!(manufacturer.addresses[0].city.as_deref(), Some("Golden"));
    assert_eq!(
        manufacturer.addresses[0].location.as_ref().and_then(|l| l.latitude),
        Some(39.7555)
    );

    assert_eq!(
        battery.dimension.as_ref().and_then(|d| d.height_unit),
        Some(LengthUnit::Millimetre)
    );
    assert_eq!(battery.warranties[0].warranty_type, Some(WarrantyType::Material));
    assert_eq!(
        battery.alternative_identifiers[0].identifier_type,
        Some(IdentifierType::ProdCode)
    );

    let dc_input = battery.dc_input.as_ref().expect("dc input");
    assert_eq!(dc_input.mppts[0].mppt_input_strings, Some(2));
    let dc_output = battery.dc_output.as_ref().expect("dc output");
    assert_eq!(dc_output.power_dc_peaks[0].power_dc_unit, Some(PowerUnit::Kilowatt));

    Ok(())
}

#[laravel::test]
async fn a_module_keeps_its_cell_certifications_and_bill_of_materials(_app: Application) -> laravel::Result<()> {
    let cell = ProdCell::factory().create().await?;
    let agency = create!(CertificationAgency {
        entity: (EntityFields::default()),
        certification_agency_name: "UL",
    })
    .await?;

    let module = create!(ProdModule {
        product: (ProductFields::default()),
        prod_cell: &cell,
        power_stc: 430.0,
        power_stc_unit: ElectricalPowerUnit::Watt,
        is_bifacial: true,
        prod_glazing: ProdGlazing {
            glazing_front: "Tempered glass"
        },
        module_elect_ratings: [ModuleElectRating {
            module_rating_condition: ModuleRatingCondition::Stc,
            power_dc: 430.0
        }],
        source_countries: [SourceCountry {
            country_of_manufacture: CountryCode::Us,
            country_cost_percentage: 0.6
        }],
        prod_certifications: [ProdCertification {
            certification_agency: &agency,
            certification_standard: StandardType::Iec61215_2021,
            firmware: Firmware {
                firmware_version: "1.2.0",
                checksum: Checksum {
                    checksum_type: ChecksumType::Sha2,
                    checksum_key: "abc123"
                },
            },
        }],
        hardware_boms: [HardwareBom {
            hardware_bom_version: "A",
            material_disclosure_checklist: Checklist {
                questions: [Question {
                    question_label: "Contains lead?"
                }],
                tags: [Tag { value: "rohs" }],
            },
        }],
    })
    .await?;

    let module = ProdModule::query()
        .with((
            ProdModule::prod_cell,
            ProdModule::prod_glazing,
            ProdModule::module_elect_ratings,
            ProdModule::source_countries,
            ProdModule::prod_certifications.with((
                ProdCertification::certification_agency,
                ProdCertification::firmware.with(Firmware::checksum),
            )),
            ProdModule::hardware_boms
                .with(HardwareBom::material_disclosure_checklist.with((Checklist::questions, Checklist::tags))),
        ))
        .find_or_fail(module.id)
        .await?;

    assert_eq!(
        module.prod_cell.as_ref().and_then(|c| c.cell_technology_type),
        Some(CellTechnology::MonoSi)
    );
    assert_eq!(module.power_stc_unit, Some(ElectricalPowerUnit::Watt));
    assert_eq!(module.is_bifacial, Some(true));
    assert_eq!(
        module.prod_glazing.as_ref().and_then(|g| g.glazing_front.as_deref()),
        Some("Tempered glass")
    );
    assert_eq!(
        module.module_elect_ratings[0].module_rating_condition,
        Some(ModuleRatingCondition::Stc)
    );
    assert_eq!(module.source_countries[0].country_of_manufacture, Some(CountryCode::Us));

    let certification = &module.prod_certifications[0];
    assert_eq!(certification.certification_standard, Some(StandardType::Iec61215_2021));
    assert_eq!(
        certification
            .certification_agency
            .as_ref()
            .and_then(|a| a.certification_agency_name.as_deref()),
        Some("UL"),
    );
    let firmware = certification.firmware.as_ref().expect("firmware");
    assert_eq!(
        firmware.checksum.as_ref().and_then(|c| c.checksum_type),
        Some(ChecksumType::Sha2)
    );

    let checklist = module.hardware_boms[0]
        .material_disclosure_checklist
        .as_ref()
        .expect("checklist");
    assert_eq!(checklist.questions[0].question_label.as_deref(), Some("Contains lead?"));
    assert_eq!(checklist.tags[0].value, "rohs");

    Ok(())
}

#[laravel::test]
async fn units_and_enums_are_stored_with_their_orange_button_names(app: Application) -> laravel::Result<()> {
    let battery = create!(ProdBattery {
        product: (ProductFields::default()),
        battery_chemistry_type: BatteryChemistry::LiFePO4,
        energy_capacity_nominal_unit: ElectricalEnergyUnit::KilowattHour,
        temperature_maximum_operating_unit: TemperatureUnit::Celsius,
    })
    .await?;

    app.assert_database_has(
        "prod_batteries",
        json!({
            "id": battery.id,
            "battery_chemistry_type": "LiFePO4",
            "energy_capacity_nominal_unit": "kWh",
            "temperature_maximum_operating_unit": "Cel",
        }),
    )
    .await;

    Ok(())
}
