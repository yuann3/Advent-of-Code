;;;; Day 4: Perilous Pier
;;;;
;;;; Run:   cargo run -p aoc-2026 --release -- 4
;;;; Test:  cargo test -p aoc-2026 day04
;;;; Emacs: SPC m k (Sly) compiles, loads, and prints both answers;
;;;;        (day04::test) at the REPL checks the example.

(defpackage :day04
  (:use :cl)
  (:export :part1 :part2 :main))

(in-package :day04)

;; Read-time path of this file, so the input is found no matter where
;; SBCL was started or where Sly puts the compiled fasl.
(defparameter *input-path*
  (merge-pathnames "../input/day04.in" #.(or *compile-file-truename* *load-truename*)))

(defparameter *example* "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
")

(defun parse (input)
  (with-input-from-string (s input)
    (loop for line = (read-line s nil) while line collect line)))

(defun part1 (input)
  (let ((lines (parse input)))
    (length lines)))

(defun part2 (input)
  (let ((lines (parse input)))
    (length lines)))

(defun test ()
  (assert (equal (part1 *example*) 16))
  ;; (assert (equal (part2 *example*) :todo))
  :ok)

(defun read-file (path)
  (with-open-file (s path)
    (let ((text (make-string (file-length s))))
      (subseq text 0 (read-sequence text s)))))

(defun main ()
  (let ((input (read-file *input-path*)))
    (format t "Part 1: ~a~%Part 2: ~a~%" (part1 input) (part2 input))))

;; Loading the file in Sly prints the answers; cargo loads it without this.
#-aoc-cargo (main)
