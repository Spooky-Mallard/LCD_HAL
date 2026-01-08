use arduino_hal::{delay_ns, delay_us, hal::port::Dynamic, port::{Pin, PinOps, mode::Output}};

pub struct LCD {
    rs: Pin<Output,Dynamic>,
    enable: Pin<Output,Dynamic>,
    data: [Pin<Output, Dynamic>; 4]


}

impl LCD{
    pub fn new(
        rs: Pin<Output,Dynamic>,
        enable: Pin<Output,Dynamic>,
        data: [Pin<Output, Dynamic>; 4]
    ) -> Self
    {
        let mut lcd = LCD{rs, enable, data};
        lcd.init();
        lcd
    }

    fn init(&mut self) {
        self.rs.set_low();
        self.enable.set_low();

        delay_us(50); //wait for initialization
 
        // Now we are in 4-bit mode
        self.send_command(0x28); // Function set
        self.send_command(0x0E); // Display ON, cursor ON
        self.send_command(0x06); // Entry mode
        self.send_command(0x01); // Clear display
        arduino_hal::delay_ms(2);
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

        self.setup_data(cmd >> 4);
        self.pulse_enable();

        self.setup_data(cmd & 0x0F);
        self.pulse_enable();
        delay_us(50);
    }

    fn send_data(&mut self, data: u8) {
        self.rs.set_high();

        self.setup_data(data >> 4);
        self.pulse_enable();

        self.setup_data(data & 0x0F);
        self.pulse_enable();
        delay_us(50);
    }

    pub fn set_cursor(&mut self, row: u8, col: u8){
        self.rs.set_low();
        self.send_command(0x80 | if row == 0 { 0x00 + col} else{0x40 + col}); // Set DDRAM address instruction
        // col range is 0x00 - 0x27 on first row and 0x40 - 0x67 on 2nd row
    }

    pub fn print(&mut self, message: &str){
        for byte in message.bytes(){
            self.send_data(byte);
        }
    }

}