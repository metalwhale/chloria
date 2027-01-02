import sys

from paddleocr import PaddleOCR

if __name__ == "__main__":
    input_file_path = sys.argv[1]
    output_dir_path = sys.argv[2]
    ocr = PaddleOCR(
        return_word_box=True,
    )
    results = ocr.predict(input_file_path)
    for result in results:
        result.print()
        result.save_to_img(output_dir_path)
        result.save_to_json(output_dir_path)
