#!/bin/sh
# Run on a trusted Mac with OpenSSL 3. Use a fresh directory outside source control.
set -eu
umask 077
mkdir "$1"
cd "$1"
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes \
    -keyout web.pem -out web.crt -days 365 -subj '/CN=Aurora Edition' \
    -addext 'subjectAltName=IP:192.168.50.2' -addext 'basicConstraints=critical,CA:FALSE' \
    -addext 'extendedKeyUsage=serverAuth'
openssl x509 -in web.crt -noout -fingerprint -sha256
