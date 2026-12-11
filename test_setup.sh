#!/bin/bash

# Test script to run SQS emulator tests properly

echo "Setting up environment variables for AWS Emulator..."

# Set AWS environment variables for emulator
export AWS_ENDPOINT_URL="http://localhost:4566"
export AWS_ACCESS_KEY_ID="test"
export AWS_SECRET_ACCESS_KEY="test"
export AWS_REGION="us-east-1"

echo "Running tests with proper environment setup..."

# Run the tests with the environment variables set
cargo test --test sqs_emulator_tests -- --nocapture

echo "Test execution completed."