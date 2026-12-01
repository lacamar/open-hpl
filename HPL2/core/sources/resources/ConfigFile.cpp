/*
 * Copyright © 2009-2020 Frictional Games
 * 
 * This file is part of Amnesia: The Dark Descent.
 * 
 * Amnesia: The Dark Descent is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version. 

 * Amnesia: The Dark Descent is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with Amnesia: The Dark Descent.  If not, see <https://www.gnu.org/licenses/>.
 */

#include "resources/ConfigFile.h"
#include "system/String.h"
#include "system/LowLevelSystem.h"
#include "resources/FileSearcher.h"
#include "system/RustXml.h"
#include "resources/RustResourcesH2.h"

#include "system/Platform.h"

#include <stdio.h>

namespace hpl {

	tConfigReadHook gpConfigReadHook = NULL;

	//////////////////////////////////////////////////////////////////////////
	// CONSTRUCTORS
	//////////////////////////////////////////////////////////////////////////

	//-----------------------------------------------------------------------

	cConfigFile::cConfigFile(const tWString& asFile, const tWString& asAltPath)
	{
		if (asAltPath.length() && cPlatform::FileExists(asAltPath + asFile)) {
			msFile = asAltPath + asFile;
		} else {
			msFile = asFile;
		}
		mpRs = ohpl_h2_cfg_new();
		//mpFileSearcher = apFileSearcher;

		mbUseCRC = false;
	}

	cConfigFile::~cConfigFile()
	{
		ohpl_h2_cfg_free(mpRs);
	}

	//-----------------------------------------------------------------------

	//////////////////////////////////////////////////////////////////////////
	// PUBLIC METHODS
	//////////////////////////////////////////////////////////////////////////

	//-----------------------------------------------------------------------
	
	bool cConfigFile::Load()
	{
		const char *sName = mbUseCRC ? "binary config" : "config";
		switch(ohpl_h2_cfg_load(mpRs, reinterpret_cast<const uint32_t*>(msFile.data()), msFile.size(), mbUseCRC))
		{
		case 0: return true;
		case 1: Error("Unable to open %s file '%s'!\n", sName, cString::To8Char(msFile).c_str()); break;
		case 2: Error("CRC check for binary config file '%s' failed!\n", cString::To8Char(msFile).c_str()); break;
		default: if(mbUseCRC) Error("Parsing binary config file '%s' failed!\n", cString::To8Char(msFile).c_str()); break;
		}
		return false;
	}

	//-----------------------------------------------------------------------

	bool cConfigFile::Save()
	{
		if(ohpl_h2_cfg_save(mpRs, reinterpret_cast<const uint32_t*>(msFile.data()), msFile.size(), mbUseCRC) == 0) return true;
		Error("Unable to save %sconfig file '%s'!\n", mbUseCRC ? "bin " : "", cString::To8Char(msFile).c_str());
		return false;
	}

	//-----------------------------------------------------------------------

	void cConfigFile::SetString(const tString& asLevel, const tString& asName, const tString& asVal)
	{
		ohpl_h2_cfg_set(mpRs, asLevel.c_str(), asLevel.size(), asName.c_str(), asName.size(), asVal.c_str(), asVal.size());
	}
	//-----------------------------------------------------------------------

	void cConfigFile::SetInt(const tString& asLevel, const tString& asName, int alVal)
	{
		ohpl_h2_cfg_set_int(mpRs, asLevel.c_str(), asLevel.size(), asName.c_str(), asName.size(), alVal);
	}
	
	//-----------------------------------------------------------------------
	
	void cConfigFile::SetFloat(const tString& asLevel, const tString& asName, float afVal)
	{
		ohpl_h2_cfg_set_float(mpRs, asLevel.c_str(), asLevel.size(), asName.c_str(), asName.size(), afVal);
	}
	
	//-----------------------------------------------------------------------

	void cConfigFile::SetBool(const tString& asLevel, const tString& asName, bool abVal)
	{
		ohpl_h2_cfg_set_bool(mpRs, asLevel.c_str(), asLevel.size(), asName.c_str(), asName.size(), abVal);
	}

	void cConfigFile::SetVector2f(const tString& asLevel, const tString& asName, const cVector2f& avVal)
	{
		const float vVals[] = {avVal.x, avVal.y};
		ohpl_h2_cfg_set_floats(mpRs, asLevel.c_str(), asLevel.size(), asName.c_str(), asName.size(), vVals, 2);
	}
	void cConfigFile::SetVector3f(const tString& asLevel, const tString& asName, const cVector3f& avVal)
	{
		const float vVals[] = {avVal.x, avVal.y, avVal.z};
		ohpl_h2_cfg_set_floats(mpRs, asLevel.c_str(), asLevel.size(), asName.c_str(), asName.size(), vVals, 3);
	}
	void cConfigFile::SetVector2l(const tString& asLevel, const tString& asName, const cVector2l& avVal)
	{
		const int vVals[] = {avVal.x, avVal.y};
		ohpl_h2_cfg_set_ints(mpRs, asLevel.c_str(), asLevel.size(), asName.c_str(), asName.size(), vVals, 2);
	}
	void cConfigFile::SetVector3l(const tString& asLevel, const tString& asName, const cVector3l& avVal)
	{
		const int vVals[] = {avVal.x, avVal.y, avVal.z};
		ohpl_h2_cfg_set_ints(mpRs, asLevel.c_str(), asLevel.size(), asName.c_str(), asName.size(), vVals, 3);
	}

	//-----------------------------------------------------------------------

	tString cConfigFile::GetString(const tString& asLevel, const tString& asName, const tString& asDefault)
	{
		const char *sVal = GetCharArray(asLevel,asName);
		if(sVal==NULL){
			return asDefault;
		}

		return sVal;
	}

	tWString cConfigFile::GetStringW(const tString& asLevel, const tString& asName, const tWString& asDefault)
	{
		tString str = GetString(asLevel,asName,cString::To8Char(asDefault));

		return cString::To16Char(str);
	}

	int cConfigFile::GetInt(const tString& asLevel, const tString& asName, int alDefault)
	{
		const char *sVal = GetCharArray(asLevel,asName);
		if(sVal==NULL) return alDefault;
		
		return cString::ToInt(sVal,alDefault);
	}
	
	float cConfigFile::GetFloat(const tString& asLevel, const tString& asName,float afDefault)
	{
		const char *sVal = GetCharArray(asLevel,asName);
		if(sVal==NULL) return afDefault;

		return cString::ToFloat(sVal,afDefault);
	}

	bool cConfigFile::GetBool(const tString& asLevel, const tString& asName, bool abDefault)
	{
		const char *sVal = GetCharArray(asLevel,asName);
		if(sVal==NULL) return abDefault;
        
		return cString::ToBool(sVal,abDefault);
	}

	//-----------------------------------------------------------------------
	
	cVector2f cConfigFile::GetVector2f(const tString& asLevel, const tString& asName, const cVector2f& avDefault)
	{
		return cString::ToVector2f(GetCharArray(asLevel,asName),avDefault);
	}
	
	cVector3f cConfigFile::GetVector3f(const tString& asLevel, const tString& asName, const cVector3f& avDefault)
	{
		return cString::ToVector3f(GetCharArray(asLevel,asName),avDefault);
	}

	//-----------------------------------------------------------------------

	cVector2l cConfigFile::GetVector2l(const tString& asLevel, const tString& asName, const cVector2l& avDefault)
	{
		return cString::ToVector2l(GetCharArray(asLevel,asName),avDefault);
	}

	cVector3l cConfigFile::GetVector3l(const tString& asLevel, const tString& asName, const cVector3l& avDefault)
	{
		return cString::ToVector3l(GetCharArray(asLevel,asName),avDefault);
	}

	//-----------------------------------------------------------------------


	cColor cConfigFile::GetColor(const tString& asLevel, const tString& asName, const cColor& aDefault)
	{
		return cString::ToColor(GetCharArray(asLevel,asName),aDefault);
	}

	//-----------------------------------------------------------------------

	//////////////////////////////////////////////////////////////////////////
	// PRIVATE METHODS
	//////////////////////////////////////////////////////////////////////////

	//-----------------------------------------------------------------------

	const char* cConfigFile::GetCharArray(tString asLevel, tString asName)
	{
		bool bFound = ohpl_h2_cfg_get(mpRs, asLevel.c_str(), asLevel.size(), asName.c_str(), asName.size(), OhplXmlAssign, &msTempValue);
		if(gpConfigReadHook) gpConfigReadHook(msFile, asLevel, asName, bFound ? msTempValue.c_str() : NULL);
		return bFound ? msTempValue.c_str() : NULL;
	}

    //-----------------------------------------------------------------------
}
