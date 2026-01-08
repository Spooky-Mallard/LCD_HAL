use arduino_hal::{delay_ms, delay_ns, hal::port::Dynamic, port::{Pin, mode::Output}};

mod lcd{}
use crate::lcd::LcdTransport;


pub struct SerialTransfer{
    command: u8,
    serial_pin: Pin<Output, Dynamic>,
    str_clk: Pin<Output, Dynamic>,
    ser_clk: Pin<Output, Dynamic>
}

impl SerialTransfer {
    pub fn new(
        serial_pin: Pin<Output, Dynamic>,
        str_clk: Pin<Output, Dynamic>,
        ser_clk: Pin<Output, Dynamic>
    )-> Self
    {
        let mut instance = Self { 
            command: 0, 
            serial_pin, 
            str_clk, 
            ser_clk 
        };
        
        // Initialize pins to known state
        instance.serial_pin.set_low();
        instance.str_clk.set_low();
        instance.ser_clk.set_low();
        
        instance
    }
}

impl LcdTransport for SerialTransfer{
    fn init(&mut self) {
        self.command = 0;
      
    }

    fn setup_data(&mut self, nibble: u8) {
        let ctr_bits =  self.command & 0xC0; // 0b 1100 000 (This is to Isolate the 1st 2 bits)
        self.command = ctr_bits | nibble << 2 ;

        for bit in 0..8{
            let lsb = (self.command >> bit) & 0x01;
            
            if lsb == 1 {
                self.serial_pin.set_high();
            } else {
                self.serial_pin.set_low();
            }
            
            delay_ns(48);
            self.ser_clk.set_high();
            delay_ns(48);
            self.ser_clk.set_low();
        }
        delay_ns(48);
        self.str_clk.set_high();
        delay_ns(48);
        self.str_clk.set_low();
    }

    fn pulse_enable(&mut self) {
        let rs_bit = (self.command & 0x80) >> 6; // 0b 1000 0000 (This is to isolate the 1st bit)
        let nibble = (self.command & 0x3C) >> 2; // 0b 0011 1100 (This isolates the bit5 to bit 2)
        self.command = (rs_bit | 0x01) << 6;
        self.setup_data(nibble);
        self.command = rs_bit << 6;
        delay_ns(230);
        self.setup_data(nibble);
        delay_ns(230);
        
    }

    fn send_command(&mut self, cmd: u8) {
        self.command = 0x00; // 0b 0000 0000 (This sets bit 1 to 0 and the rest will be 0)
    }

    fn send_data(&mut self, data: u8) {
        self.command = 0x80; // 0b 1000 0000 (This sets bit 1 to 1 and the rest will be 0)
    }

    fn set_cursor(&mut self, row: u8, col: u8) {
        self.command = 0x00; // 0b 0000 0000 (This sets bit 1 to 0 and the rest will be 0)
    }

}

pub struct GPIOTransfer{
    rs: Pin<Output,Dynamic>,
    enable: Pin<Output,Dynamic>,
    data: [Pin<Output, Dynamic>; 4]
}
impl GPIOTransfer{
    fn new(
        rs: Pin<Output,Dynamic>,
        enable: Pin<Output,Dynamic>,
        data: [Pin<Output, Dynamic>; 4]
    ) -> Self {
        Self { rs, enable, data }
    }
}

impl LcdTransport for GPIOTransfer{

    fn init(&mut self) {
        self.rs.set_low();
        self.enable.set_low();

    }

    fn setup_data(&mut self, nibble: u8){
        for (i,pin) in self.data.iter_mut().enumerate(){
            let value = (nibble >> i) & 0x01;
            if value == 1 {
                pin.set_high();
            }else{
                pin.set_low();
            }
        }
    }

    fn pulse_enable(&mut self){
        self.enable.set_high();
        delay_ns(450);
        self.enable.set_low();
        delay_ns(450);
    }

    fn send_command(&mut self, cmd: u8) {
        self.rs.set_low();
    }

    fn send_data(&mut self, data: u8) {
        self.rs.set_high();
    }

    fn set_cursor(&mut self, row: u8, col: u8){
        self.rs.set_low();
    }
}