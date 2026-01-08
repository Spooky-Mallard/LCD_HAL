use arduino_hal::{delay_us};

pub trait LcdTransport{
    fn init(&mut self);

    fn setup_data(&mut self, nibble: u8);

    fn pulse_enable(&mut self);

    fn send_command(&mut self, cmd: u8);

    fn send_data(&mut self, data: u8);

    fn set_cursor(&mut self, row: u8, col: u8);

}

pub struct LCD<T: LcdTransport> {

    transport: T

}

impl<T: LcdTransport> LCD<T>{
    pub fn new(
        transport: T
    ) -> Self
    {
        let mut lcd = LCD{transport};
        lcd.init();
        lcd
    }
    fn init(&mut self){
        self.transport.init();

        delay_us(50); //wait for initialization
 
        // Now we are in 4-bit mode
        self.send_command(0x28); // Function set
        self.send_command(0x0E); // Display ON, cursor ON
        self.send_command(0x06); // Entry mode
        self.send_command(0x01); // Clear display
        arduino_hal::delay_ms(2);
    }

    fn send_command(&mut self, cmd: u8){
        self.transport.send_command(cmd);
        
        self.transport.setup_data(cmd >> 4);
        self.transport.pulse_enable();

        self.transport.setup_data(cmd & 0x0F);
        self.transport.pulse_enable();
        delay_us(50);
    }

    fn send_data(&mut self, data: u8){
        self.transport.send_data(data);

        self.transport.setup_data(data >> 4);
        self.transport.pulse_enable();

        self.transport.setup_data(data & 0x0F);
        self.transport.pulse_enable();
        delay_us(50);
    }

    pub fn set_cursor(&mut self, row: u8, col: u8){
        self.transport.set_cursor(row, col);
        self.send_command(0x80 | if row == 0 { 0x00 + col} else{0x40 + col}); // Set DDRAM address instruction
        // col range is 0x00 - 0x27 on first row and 0x40 - 0x67 on 2nd row
    }

    pub fn print(&mut self, message: &str){
        for byte in message.bytes(){
            self.send_data(byte);
        }
    }

}