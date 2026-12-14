use razinux_protocol::{
    frame25::{Protocol25Encoder, Reply},
    naga_pro::{
        AssignmentLayer, ButtonBankPage, ButtonBankRow, Command, Error, Query, RECEIVER_PRODUCT_ID,
        Response, WIRED_PRODUCT_ID,
    },
    protocol25::CommandStatus,
};

#[test]
fn wired_button_bank_decodes_the_measured_short_final_page() {
    let query = Query::SlotOneButtonBankPage {
        layer: AssignmentLayer::Hypershift,
        page: ButtonBankPage::Fourth,
    };
    assert!(query.supports_usb_product(WIRED_PRODUCT_ID));
    assert!(!query.supports_usb_product(RECEIVER_PRODUCT_ID));
    let command = Command::from(query);
    let request = command.encode(&mut Protocol25Encoder::default()).unwrap();
    assert_eq!(&request[5..11], &[80, 2, 0x8e, 1, 1, 27]);

    // Measured slot 1, Hypershift, row offset 27 on wired firmware 2.1.0.0.
    let mut payload = [0; 80];
    payload[..27].copy_from_slice(&[
        1, 1, 27, 4, 1, 1, 4, 0, 0, 0, 0, 9, 1, 1, 9, 0, 0, 0, 0, 10, 1, 1, 10, 0, 0, 0, 0,
    ]);
    let decode = |payload| {
        command.decode(Reply {
            status: CommandStatus::Success,
            payload,
        })
    };
    let response = decode(&payload).unwrap();
    assert!(query.matches_response(&response));
    assert_eq!(
        response,
        Response::SlotOneButtonBankPage {
            layer: AssignmentLayer::Hypershift,
            page: ButtonBankPage::Fourth,
            rows: [4, 9, 10]
                .map(|selector| ButtonBankRow {
                    selector,
                    function_id: 1,
                    data_size: 1,
                    data: [selector, 0, 0, 0, 0],
                })
                .to_vec(),
        }
    );
    assert_eq!(
        decode(&payload[..27]),
        Err(Error::PayloadLength {
            expected: 80,
            actual: 27,
        })
    );
    let mut wrong_bank = payload;
    wrong_bank[1] = 0;
    assert_eq!(decode(&wrong_bank), Err(Error::SelectorMismatch));

    let mut invalid_row = payload;
    invalid_row[5] = 6;
    assert_eq!(decode(&invalid_row), Err(Error::InvalidButtonBankPage));
}
