#!/bin/bash
PACKAGE_NAME=""
#entity
dotnet publish _entity.csproj -c Release -o ./output

PATH_OUT="../Assets/EvoPackage//Runtime/entity"
mkdir -p  "$PATH_OUT"
cp "./output/_entity.dll" "$PATH_OUT"