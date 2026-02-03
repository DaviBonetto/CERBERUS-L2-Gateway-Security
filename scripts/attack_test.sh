#!/bin/bash
# =============================================================================
# CERBERUS Attack Test Script
# Simulates rate limiting by sending 20 rapid requests
# =============================================================================

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

echo ""
echo "╔═══════════════════════════════════════════════════════════════╗"
echo "║            CERBERUS RATE LIMIT ATTACK SIMULATION              ║"
echo "╚═══════════════════════════════════════════════════════════════╝"
echo ""

BASE_URL="${BASE_URL:-http://localhost:8080}"
ENDPOINT="/secure"
TOTAL_REQUESTS=20

echo -e "${CYAN}Target:${NC} ${BASE_URL}${ENDPOINT}"
echo -e "${CYAN}Total Requests:${NC} ${TOTAL_REQUESTS}"
echo -e "${CYAN}Expected:${NC} First 10 pass, last 10 get 429"
echo ""
echo "═══════════════════════════════════════════════════════════════"
echo ""

SUCCESS=0
BLOCKED=0

for i in $(seq 1 $TOTAL_REQUESTS); do
    RESPONSE=$(curl -s -o /dev/null -w "%{http_code}" \
        -H "x-titan-key: TITAN-SECRET-KEY" \
        "${BASE_URL}${ENDPOINT}")
    
    if [ "$RESPONSE" == "200" ]; then
        echo -e "[${i}/20] ${GREEN}✓ 200 OK${NC} - Request allowed"
        ((SUCCESS++))
    elif [ "$RESPONSE" == "429" ]; then
        echo -e "[${i}/20] ${YELLOW}⚠ 429 Too Many Requests${NC} - Rate limited"
        ((BLOCKED++))
    elif [ "$RESPONSE" == "401" ]; then
        echo -e "[${i}/20] ${RED}✗ 401 Unauthorized${NC} - Auth failed"
    else
        echo -e "[${i}/20] ${RED}✗ ${RESPONSE}${NC} - Unexpected response"
    fi
    
    # Small delay to avoid overwhelming
    sleep 0.1
done

echo ""
echo "═══════════════════════════════════════════════════════════════"
echo ""
echo -e "${CYAN}Results:${NC}"
echo -e "  Successful requests: ${GREEN}${SUCCESS}${NC}/10"
echo -e "  Blocked requests:    ${YELLOW}${BLOCKED}${NC}/10"
echo ""

if [ $SUCCESS -le 10 ] && [ $BLOCKED -ge 10 ]; then
    echo -e "${GREEN}✅ RATE LIMITING IS WORKING CORRECTLY!${NC}"
    echo ""
    exit 0
else
    echo -e "${YELLOW}⚠ Rate limiting may not be configured correctly${NC}"
    echo ""
    exit 1
fi
