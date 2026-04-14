use esp_idf_svc::hal::adc::attenuation;
use esp_idf_svc::hal::adc::oneshot::{config::AdcChannelConfig, AdcChannelDriver, AdcDriver};
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::gpio::PinDriver;
use esp_idf_svc::hal::peripherals::Peripherals;
use log::info;

fn main() -> Result<(), esp_idf_svc::sys::EspError> {
    
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take()?;
    
    
    let mut led1 = PinDriver::output(peripherals.pins.gpio2)?; 
    let mut led2 = PinDriver::output(peripherals.pins.gpio4)?; 


    let adc = AdcDriver::new(peripherals.adc1)?;
    
    let adc_config = AdcChannelConfig {
        attenuation: attenuation::DB_12,
        ..Default::default() 
    };
    
    let mut adc_pin = AdcChannelDriver::new(&adc, peripherals.pins.gpio34, &adc_config)?;

    info!("Starting strobe sequence...");

    loop {
        
        let raw_val = adc.read(&mut adc_pin)?;
        
        let percentage = (raw_val as f32 / 4095.0) * 100.0;

    
        let blink_count = match percentage {
            p if p <= 30.0 => 3,
            p if p > 30.0 && p <= 60.0 => 6,
            _ => 9, 
        };

        info!("Potentiometer: {:.1}% -> Executing {} blinks", percentage, blink_count);

        for _ in 0..blink_count {
            led1.set_high()?;
            FreeRtos::delay_ms(50);
            led1.set_low()?;
            FreeRtos::delay_ms(50);
        }

        FreeRtos::delay_ms(200); 

        for _ in 0..blink_count {
            
            led1.set_high()?;
            led2.set_low()?;
            FreeRtos::delay_ms(50);
            
            led1.set_low()?;
            led2.set_high()?;
            FreeRtos::delay_ms(50);
        }
    
        led2.set_low()?; 
        FreeRtos::delay_ms(500); 
    }
}