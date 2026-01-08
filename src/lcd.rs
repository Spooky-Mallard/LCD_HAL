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
    // src/lcd.rs
fn init(&mut self){
    // CRITICAL: Wait for LCD to power up completely
    // HD44780 datasheet specifies minimum 40ms after Vcc rises to 4.5V
    arduino_hal::delay_ms(50);  // Add this line at the very start!
    
    self.transport.init();

    // Additional delay for transport initialization
    arduino_hal::delay_ms(15);  // Increased from 50us
    
    // Now start the 4-bit initialization sequence
    // Send 0x03 three times (8-bit mode commands)
    self.transport.send_command(0x00); // RS = 0
    self.transport.setup_data(0x03);   // Function set (8-bit)
    self.transport.pulse_enable();
    arduino_hal::delay_ms(5);          // Wait > 4.1ms
    
    self.transport.setup_data(0x03);   // Function set (8-bit) again
    self.transport.pulse_enable();
    delay_us(150);                     // Wait > 100us
    
    self.transport.setup_data(0x03);   // Function set (8-bit) third time
    self.transport.pulse_enable();
    delay_us(150);
    
    self.transport.setup_data(0x02);   // Now switch to 4-bit mode
    self.transport.pulse_enable();
    delay_us(150);
 
    // Now we are in 4-bit mode
    self.send_command(0x28); // Function set: 4-bit, 2 lines, 5x8 dots
    self.send_command(0x0E); // Display ON, cursor OFF, blink OFF
    self.send_command(0x06); // Entry mode: increment, no shift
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